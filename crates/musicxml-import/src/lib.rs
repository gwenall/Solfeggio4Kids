//! Bounded MusicXML partwise import. Written pitch and notation bypass MIDI inference.
//! Unsupported musical constructs fail explicitly rather than producing a plausible wrong score.
use music_core::*;
use roxmltree::{Document, Node};
use std::{
    collections::{BTreeMap, BTreeSet},
    io::Read,
    path::Path,
};
use thiserror::Error;

const MAX_BYTES: usize = 16 * 1024 * 1024;
const MAX_NOTES: usize = 100_000;
const MAX_EVENTS: usize = 200_000;

#[derive(Debug, Error)]
#[error("MusicXML: {0}")]
pub struct ImportError(pub String);
type Result<T> = std::result::Result<T, ImportError>;
fn fail<T>(message: impl Into<String>) -> Result<T> {
    Err(ImportError(message.into()))
}
fn child<'a, 'i>(node: Node<'a, 'i>, tag: &str) -> Option<Node<'a, 'i>> {
    node.children().find(|n| n.has_tag_name(tag))
}
fn text<'a, 'i>(node: Node<'a, 'i>, tag: &str) -> Option<&'a str> {
    child(node, tag).and_then(|n| n.text())
}
fn number<T: std::str::FromStr>(node: Node<'_, '_>, tag: &str) -> Result<T> {
    text(node, tag)
        .ok_or_else(|| ImportError(format!("Missing <{tag}>")))?
        .parse()
        .map_err(|_| ImportError(format!("Invalid <{tag}>")))
}
fn ticks(raw: u32, divisions: u32) -> Result<u32> {
    let scaled = u64::from(raw) * u64::from(TICKS_PER_QUARTER);
    if divisions == 0 || scaled % u64::from(divisions) != 0 {
        return fail("Duration cannot be represented exactly at 960 ticks per quarter");
    }
    u32::try_from(scaled / u64::from(divisions))
        .map_err(|_| ImportError("Duration overflow".into()))
}
fn duration(note: Node<'_, '_>, actual_ticks: u32) -> Result<Duration> {
    let denominator = match text(note, "type") {
        Some("whole") => 1,
        Some("half") => 2,
        Some("quarter") => 4,
        Some("eighth") => 8,
        Some("16th") => 16,
        Some("32nd") => 32,
        Some("64th") => 64,
        Some(other) => return fail(format!("Unsupported note type '{other}'")),
        None => return matching_duration(actual_ticks),
    };
    let dots = note.children().filter(|n| n.has_tag_name("dot")).count();
    let tuplet = child(note, "time-modification")
        .map(|n| {
            Ok(Tuplet {
                actual: number(n, "actual-notes")?,
                normal: number(n, "normal-notes")?,
            })
        })
        .transpose()?;
    let value = Duration {
        denominator,
        dots: u8::try_from(dots).unwrap_or(255),
        tuplet,
    };
    if value.ticks().map_err(|e| ImportError(e.to_string()))? != actual_ticks {
        return fail("Written note type and duration disagree; no rhythm has been guessed");
    }
    Ok(value)
}
fn matching_duration(target: u32) -> Result<Duration> {
    for denominator in [1, 2, 4, 8, 16, 32, 64] {
        for dots in 0..=2 {
            let d = Duration {
                denominator,
                dots,
                tuplet: None,
            };
            if d.ticks().ok() == Some(target) {
                return Ok(d);
            }
        }
    }
    fail(format!("Unsupported untyped duration ({target} ticks)"))
}
fn rest_events(mut offset: u32, end: u32) -> Result<Vec<Event>> {
    let mut result = vec![];
    while offset < end {
        let remaining = end - offset;
        let mut chosen = None;
        for denominator in [1, 2, 4, 8, 16, 32, 64] {
            let duration = Duration::new(denominator);
            let length = duration.ticks().map_err(|e| ImportError(e.to_string()))?;
            if length <= remaining {
                chosen = Some((duration, length));
                break;
            }
        }
        let (duration, length) = chosen.ok_or_else(|| ImportError("An implicit gap needs an unsupported tuplet rest; write the rest explicitly in MuseScore".into()))?;
        result.push(Event {
            offset,
            duration,
            kind: EventKind::Rest,
            beam: Beam::None,
        });
        offset += length;
    }
    Ok(result)
}
fn tempo(
    sound: Node<'_, '_>,
    start: u32,
    cursor: u32,
    offset: i64,
    divisions: u32,
) -> Result<Option<Change<u32>>> {
    let Some(raw) = sound.attribute("tempo") else {
        return Ok(None);
    };
    let bpm: f64 = raw
        .parse()
        .map_err(|_| ImportError("Invalid tempo".into()))?;
    if !bpm.is_finite() || !(10.0..=600.0).contains(&bpm) {
        return fail("Tempo must be 10–600 quarter notes/minute");
    }
    let scaled = offset
        .checked_mul(i64::from(TICKS_PER_QUARTER))
        .ok_or_else(|| ImportError("Tempo offset overflow".into()))?;
    if scaled % i64::from(divisions) != 0 {
        return fail("Inexact tempo offset");
    }
    let tick = i64::from(start)
        .checked_add(i64::from(cursor))
        .and_then(|t| t.checked_add(scaled / i64::from(divisions)))
        .ok_or_else(|| ImportError("Tempo position overflow".into()))?;
    Ok(Some(Change {
        tick: u32::try_from(tick).map_err(|_| ImportError("Tempo before score start".into()))?,
        value: (60_000_000.0 / bpm).round() as u32,
        origin: Origin::Extracted,
    }))
}

/// Load uncompressed `.musicxml` / `.xml`; compressed `.mxl` must first be exported as MusicXML.
pub fn load(path: &Path) -> Result<Score> {
    let metadata = std::fs::metadata(path).map_err(|e| ImportError(e.to_string()))?;
    if !metadata.is_file() {
        return fail("Input must be a regular file");
    }
    if metadata.len() > MAX_BYTES as u64 {
        return fail("File exceeds the 16 MiB input limit");
    }
    let mut input = String::new();
    std::fs::File::open(path)
        .map_err(|e| ImportError(e.to_string()))?
        .take(MAX_BYTES as u64 + 1)
        .read_to_string(&mut input)
        .map_err(|e| ImportError(e.to_string()))?;
    parse(&input)
}

/// Preserve written pitch spelling, key signatures, timing, voices and staff assignment.
pub fn parse(input: &str) -> Result<Score> {
    if input.len() > MAX_BYTES {
        return fail("File exceeds the 16 MiB input limit");
    }
    // Ordinary external MusicXML DOCTYPEs are accepted by roxmltree without fetching the DTD.
    // Internal entity declarations are prohibited, preventing expansion and file/network access.
    if input.contains("<!ENTITY") {
        return fail("XML entity declarations are prohibited");
    }
    let doc = Document::parse_with_options(
        input,
        roxmltree::ParsingOptions {
            allow_dtd: true,
            nodes_limit: 1_000_000,
            ..Default::default()
        },
    )
    .map_err(|e| ImportError(e.to_string()))?;
    let root = doc.root_element();
    if !root.has_tag_name("score-partwise") {
        return fail("Expected a partwise MusicXML score, not compressed MXL or score-timewise");
    }
    for (tag, reason) in [
        ("grace", "Grace notes"),
        ("cue", "Cue notes"),
        ("unpitched", "Unpitched percussion"),
        ("transpose", "Transposing instruments"),
        ("repeat", "Repeat barlines (unfold repeats first)"),
        ("ending", "Volta endings (unfold repeats first)"),
        ("measure-repeat", "Measure repeats"),
        (
            "octave-shift",
            "Octave-shift lines (write the sounding pitches explicitly first)",
        ),
        ("tremolo", "Tremolos"),
        (
            "multiple-rest",
            "Multimeasure rests (disable them before exporting)",
        ),
    ] {
        if root.descendants().any(|n| n.has_tag_name(tag)) {
            return fail(format!(
                "{reason} are not yet represented by the shared score model"
            ));
        }
    }
    if root
        .descendants()
        .filter(|n| n.has_tag_name("sound"))
        .any(|n| {
            ["dacapo", "dalsegno", "tocoda", "fine", "segno", "coda"]
                .iter()
                .any(|a| n.attribute(*a).is_some())
        })
    {
        return fail("Da capo / dal segno / coda navigation must be unfolded before export");
    }
    if root
        .descendants()
        .filter(|n| n.has_tag_name("staff-lines"))
        .any(|n| n.text() != Some("5"))
    {
        return fail("Only five-line staves are supported");
    }
    let title = child(root, "work")
        .and_then(|n| text(n, "work-title"))
        .or_else(|| text(root, "movement-title"))
        .unwrap_or("Untitled score")
        .trim()
        .to_owned();
    let mut score = Score {
        title,
        parts: vec![],
        tempos: vec![],
        warnings: vec![],
        assignment_origin: Origin::Extracted,
    };
    let mut next_id = 0u32;
    let mut note_count = 0usize;
    let mut expanded_events = 0usize;
    for part_node in root.children().filter(|n| n.has_tag_name("part")) {
        if score.parts.len() >= 32 {
            return fail("At most 32 parts are supported");
        }
        let part_id = part_node
            .attribute("id")
            .ok_or_else(|| ImportError("Part is missing its id".into()))?;
        let name = child(root, "part-list")
            .and_then(|n| n.children().find(|p| p.attribute("id") == Some(part_id)))
            .and_then(|n| text(n, "part-name"))
            .unwrap_or(part_id)
            .to_owned();
        let mut staves = BTreeMap::<u8, Staff>::new();
        let mut divisions = 1u32;
        let mut time = TimeSignature::default();
        let mut key = KeySignature::default();
        let mut start = 0u32;
        let mut staff_count = 1u8;
        let mut voice_ids = BTreeMap::<String, VoiceId>::new();
        let measures: Vec<_> = part_node
            .children()
            .filter(|n| n.has_tag_name("measure"))
            .collect();
        if measures.is_empty() || measures.len() > 4096 {
            return fail("A part needs 1–4096 measures");
        }
        for (mi, measure_node) in measures.iter().enumerate() {
            let mut cursor = 0u32;
            let mut end = 0u32;
            let mut events = BTreeMap::<(u8, VoiceId), Vec<Event>>::new();
            let mut last_chord = None;
            for node in measure_node.children().filter(|n| n.is_element()) {
                match node.tag_name().name() {
                    "attributes" => {
                        if cursor != 0 {
                            return fail(
                                "Attribute changes inside a measure are unsupported; split the measure first",
                            );
                        }
                        if child(node, "divisions").is_some() {
                            divisions = number(node, "divisions")?;
                            if divisions == 0 {
                                return fail("divisions must be positive");
                            }
                        }
                        let times: Vec<_> =
                            node.children().filter(|n| n.has_tag_name("time")).collect();
                        if times.len() > 1 || times.iter().any(|t| t.attribute("number").is_some())
                        {
                            return fail(
                                "Different time signatures between staves are unsupported",
                            );
                        }
                        if let Some(t) = times.first().copied() {
                            if child(t, "senza-misura").is_some() {
                                return fail("Unmetered music is unsupported");
                            }
                            if t.children().filter(|n| n.has_tag_name("beats")).count() != 1
                                || t.children().filter(|n| n.has_tag_name("beat-type")).count() != 1
                            {
                                return fail("Composite time signatures are unsupported");
                            }
                            time = TimeSignature {
                                numerator: number(t, "beats")?,
                                denominator: number(t, "beat-type")?,
                            };
                            time.ticks().map_err(|e| ImportError(e.to_string()))?;
                        }
                        let keys: Vec<_> =
                            node.children().filter(|n| n.has_tag_name("key")).collect();
                        if keys.len() > 1 || keys.iter().any(|k| k.attribute("number").is_some()) {
                            return fail(
                                "Different key signatures between staves are not yet supported by this importer",
                            );
                        }
                        if let Some(k) = keys.first().copied() {
                            key = KeySignature {
                                fifths: number(k, "fifths")?,
                                minor: text(k, "mode") == Some("minor"),
                            };
                            if !(-7..=7).contains(&key.fifths) {
                                return fail("Unsupported key signature");
                            }
                            if let Some(mode) = text(k, "mode")
                                && !["major", "minor", "none"].contains(&mode)
                            {
                                score.warnings.push(Warning::new("musicxml-mode", format!("Modal name '{mode}' is not encoded; its written key signature and pitches are preserved.")));
                            }
                        }
                        if child(node, "staves").is_some() {
                            let count = number(node, "staves")?;
                            if mi > 0 && count != staff_count {
                                return fail("Changing the number of staves is unsupported");
                            }
                            staff_count = count;
                        }
                        if !(1..=8).contains(&staff_count) {
                            return fail("A part needs 1–8 staves");
                        }
                        for c in node.children().filter(|n| n.has_tag_name("clef")) {
                            let staff = c
                                .attribute("number")
                                .unwrap_or("1")
                                .parse::<u8>()
                                .map_err(|_| ImportError("Invalid clef staff".into()))?;
                            let clef = match (text(c, "sign"), text(c, "line")) {
                                (Some("G"), Some("2")) => Clef::Treble,
                                (Some("F"), Some("4")) => Clef::Bass,
                                _ => {
                                    return fail(
                                        "Only standard treble and bass clefs are supported",
                                    );
                                }
                            };
                            if child(c, "clef-octave-change").is_some() {
                                return fail("Octave-transposing clefs are unsupported");
                            }
                            if let Some(old) = staves.get(&staff)
                                && old.clef != clef
                            {
                                return fail(
                                    "Clef changes are not yet represented by the shared score model",
                                );
                            }
                            staves.entry(staff).or_insert(Staff {
                                id: staff,
                                clef,
                                hand: None,
                                measures: vec![],
                            });
                        }
                    }
                    "backup" => {
                        cursor = cursor
                            .checked_sub(ticks(number(node, "duration")?, divisions)?)
                            .ok_or_else(|| {
                                ImportError("Backup moves before measure start".into())
                            })?;
                        last_chord = None;
                    }
                    "forward" => {
                        cursor = cursor
                            .checked_add(ticks(number(node, "duration")?, divisions)?)
                            .ok_or_else(|| ImportError("Forward overflow".into()))?;
                        end = end.max(cursor);
                        last_chord = None;
                    }
                    "note" => {
                        note_count += 1;
                        if note_count > MAX_NOTES {
                            return fail("Score exceeds the 100,000-note limit");
                        }
                        if node.attribute("print-object") == Some("no") {
                            return fail(
                                "Hidden notes/rests need review before educational export",
                            );
                        }
                        let staff: u8 = text(node, "staff")
                            .unwrap_or("1")
                            .parse()
                            .map_err(|_| ImportError("Invalid staff number".into()))?;
                        if staff == 0 || staff > staff_count {
                            return fail("Note refers to an undeclared staff");
                        }
                        let voice_name = text(node, "voice").unwrap_or("1").to_owned();
                        if !voice_ids.contains_key(&voice_name) && voice_ids.len() >= 32 {
                            return fail("At most 32 voices per part are supported");
                        }
                        let next_voice = u8::try_from(voice_ids.len())
                            .map_err(|_| ImportError("Too many voices".into()))?;
                        let voice_id = *voice_ids.entry(voice_name).or_insert(VoiceId(next_voice));
                        let length = ticks(number(node, "duration")?, divisions)?;
                        if length == 0 {
                            return fail("Zero-duration note");
                        }
                        let value = duration(node, length)?;
                        let is_chord = child(node, "chord").is_some();
                        let offset = if is_chord {
                            match last_chord {
                                Some((s, v, o)) if (s, v) == (staff, voice_id) => o,
                                _ => {
                                    return fail(
                                        "Chord continuation has no matching preceding note",
                                    );
                                }
                            }
                        } else {
                            cursor
                        };
                        let kind = if child(node, "rest").is_some() {
                            EventKind::Rest
                        } else {
                            let p = child(node, "pitch")
                                .ok_or_else(|| ImportError("Note has no written pitch".into()))?;
                            let class = match text(p, "step") {
                                Some("C") => PitchClass::C,
                                Some("D") => PitchClass::D,
                                Some("E") => PitchClass::E,
                                Some("F") => PitchClass::F,
                                Some("G") => PitchClass::G,
                                Some("A") => PitchClass::A,
                                Some("B") => PitchClass::B,
                                _ => return fail("Invalid written pitch step"),
                            };
                            let accidental =
                                text(p, "alter").unwrap_or("0").parse::<i8>().map_err(|_| {
                                    ImportError("Microtonal alterations are unsupported".into())
                                })?;
                            let pitch = Pitch {
                                class,
                                accidental,
                                octave: number(p, "octave")?,
                            };
                            pitch.midi().map_err(|e| ImportError(e.to_string()))?;
                            let ties: Vec<_> =
                                node.children()
                                    .filter(|n| n.has_tag_name("tie"))
                                    .chain(child(node, "notations").into_iter().flat_map(|n| {
                                        n.children().filter(|n| n.has_tag_name("tied"))
                                    }))
                                    .collect();
                            let note = Note {
                                id: NoteId(next_id),
                                pitch,
                                velocity: 80,
                                source: None,
                                tie_from: ties.iter().any(|n| n.attribute("type") == Some("stop")),
                                tie_to: ties.iter().any(|n| n.attribute("type") == Some("start")),
                            };
                            next_id += 1;
                            EventKind::Chord(vec![note])
                        };
                        if node.children().any(|n| {
                            n.has_tag_name("beam")
                                && matches!(n.text(), Some("forward hook" | "backward hook"))
                        }) && !score
                            .warnings
                            .iter()
                            .any(|w| w.code == "musicxml-beam-hook")
                        {
                            score.warnings.push(Warning::new("musicxml-beam-hook", "Partial beam hooks are rendered as ordinary flags; note durations are preserved."));
                        }
                        let beam = node
                            .children()
                            .find(|n| {
                                n.has_tag_name("beam")
                                    && n.attribute("number").unwrap_or("1") == "1"
                            })
                            .and_then(|n| n.text())
                            .map(|s| match s {
                                "begin" => Beam::Begin,
                                "continue" => Beam::Continue,
                                "end" => Beam::End,
                                _ => Beam::None,
                            })
                            .unwrap_or(Beam::None);
                        let list = events.entry((staff, voice_id)).or_default();
                        if is_chord {
                            let previous = list
                                .last_mut()
                                .ok_or_else(|| ImportError("Missing chord".into()))?;
                            if previous.duration.ticks().ok() != Some(length) {
                                return fail(
                                    "Chord tones with different durations need independent voices",
                                );
                            }
                            match (&mut previous.kind, kind) {
                                (EventKind::Chord(old), EventKind::Chord(new)) => old.extend(new),
                                _ => return fail("Rest inside chord"),
                            }
                        } else {
                            list.push(Event {
                                offset,
                                duration: value,
                                kind,
                                beam,
                            });
                            cursor = offset
                                .checked_add(length)
                                .ok_or_else(|| ImportError("Note position overflow".into()))?;
                            last_chord = Some((staff, voice_id, offset));
                            end = end.max(cursor);
                        }
                    }
                    "direction" => {
                        if let Some(sound) = child(node, "sound") {
                            let offset: i64 = text(node, "offset")
                                .unwrap_or("0")
                                .parse()
                                .map_err(|_| ImportError("Invalid tempo offset".into()))?;
                            if let Some(t) = tempo(sound, start, cursor, offset, divisions)? {
                                score.tempos.push(t);
                            }
                        }
                    }
                    "sound" => {
                        if let Some(t) = tempo(node, start, cursor, 0, divisions)? {
                            score.tempos.push(t);
                        }
                    }
                    _ => {}
                }
            }
            let nominal = time.ticks().map_err(|e| ImportError(e.to_string()))?;
            let length = if measure_node.attribute("implicit") == Some("yes") {
                end
            } else {
                nominal
            };
            if end > length || length == 0 {
                return fail(format!(
                    "Measure {} has unsupported duration {end} (expected {length})",
                    mi + 1
                ));
            }
            for staff_number in 1..=staff_count {
                let staff = staves.entry(staff_number).or_insert(Staff {
                    id: staff_number,
                    clef: Clef::Treble,
                    hand: None,
                    measures: vec![],
                });
                let mut voices = vec![];
                for ((s, id), mut list) in events.clone() {
                    if s != staff_number {
                        continue;
                    }
                    list.sort_by_key(|e| e.offset);
                    let mut filled = vec![];
                    let mut position = 0;
                    for e in list {
                        if e.offset < position {
                            return fail(
                                "Overlapping events in one voice; assign separate voices in MuseScore",
                            );
                        }
                        filled.extend(rest_events(position, e.offset)?);
                        position = e.offset
                            + e.duration.ticks().map_err(|e| ImportError(e.to_string()))?;
                        filled.push(e);
                    }
                    filled.extend(rest_events(position, length)?);
                    expanded_events += filled.len();
                    if expanded_events > MAX_EVENTS {
                        return fail("Score exceeds the 200,000-event expansion limit");
                    }
                    voices.push(Voice { id, events: filled });
                }
                staff.measures.push(Measure {
                    number: (mi + 1) as u32,
                    start,
                    length,
                    time,
                    key,
                    voices,
                });
            }
            start = start
                .checked_add(length)
                .ok_or_else(|| ImportError("Score duration overflow".into()))?;
        }
        for staff in staves.values_mut() {
            if staff.measures.len() != measures.len() {
                return fail("Staves introduced after the first measure are unsupported");
            }
            let ids: BTreeSet<_> = staff
                .measures
                .iter()
                .flat_map(|m| m.voices.iter().map(|v| v.id))
                .collect();
            let ids = if ids.is_empty() {
                BTreeSet::from([VoiceId(0)])
            } else {
                ids
            };
            for measure in &mut staff.measures {
                for id in &ids {
                    if !measure.voices.iter().any(|v| v.id == *id) {
                        let rests = rest_events(0, measure.length)?;
                        expanded_events += rests.len();
                        if expanded_events > MAX_EVENTS {
                            return fail("Score exceeds the 200,000-event expansion limit");
                        }
                        measure.voices.push(Voice {
                            id: *id,
                            events: rests,
                        });
                    }
                }
                measure.voices.sort_by_key(|v| v.id);
            }
        }
        score.parts.push(Part {
            name,
            staves: staves.into_values().collect(),
        });
    }
    for (tag, label) in [
        ("slur", "Slurs"),
        ("articulations", "Articulations"),
        ("dynamics", "Dynamics"),
        ("lyric", "Lyrics"),
        ("pedal", "Pedal markings"),
        ("wedge", "Hairpins"),
        ("ornaments", "Ornaments"),
        ("fermata", "Fermatas"),
        ("arpeggiate", "Arpeggiation markings"),
        ("words", "Text directions"),
    ] {
        if root.descendants().any(|n| n.has_tag_name(tag)) {
            score.warnings.push(Warning::new("musicxml-appearance", format!("{label} are not represented in this educational export; notes and rhythms are preserved.")));
        }
    }
    score.tempos.sort_by_key(|t| t.tick);
    score.tempos.dedup_by_key(|t| (t.tick, t.value));
    if score
        .tempos
        .windows(2)
        .any(|pair| pair[0].tick == pair[1].tick && pair[0].value != pair[1].value)
    {
        return fail("Parts specify conflicting tempos at the same score position");
    }
    if let Some(primary) = score.parts.first().and_then(|p| p.staves.first()) {
        for staff in score.parts.iter().flat_map(|p| &p.staves) {
            if staff.measures.len() != primary.measures.len()
                || staff
                    .measures
                    .iter()
                    .zip(&primary.measures)
                    .any(|(a, b)| a.start != b.start || a.length != b.length || a.time != b.time)
            {
                return fail(
                    "Parts must have aligned measures and time signatures; review pickup measures in MuseScore",
                );
            }
        }
    }
    score.validate().map_err(|e| ImportError(e.to_string()))?;
    Ok(score)
}
