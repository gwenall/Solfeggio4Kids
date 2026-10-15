//! Bounded SMF import, with per-channel sustain, overlapping-note pairing, and a tempo map.
use midly::{Format, MetaMessage, MidiMessage, Smf, Timing, TrackEventKind};
use music_core::{
    Change, KeySignature, NoteId, Origin, SourceRef, TICKS_PER_QUARTER, TimeSignature, Warning,
};
use serde::{Deserialize, Serialize};
use std::{
    collections::{BTreeMap, VecDeque},
    fs,
    io::Read,
    path::Path,
};
use thiserror::Error;

pub const MAX_BYTES: usize = 16 * 1024 * 1024;
pub const MAX_EVENTS: usize = 500_000;
pub const MAX_NOTES: usize = 50_000;
pub const MAX_QUARTERS: f64 = 20_000.0;
#[derive(Debug, Error)]
pub enum ImportError {
    #[error("Could not read MIDI: {0}")]
    Io(#[from] std::io::Error),
    #[error("Invalid MIDI: {0}")]
    Invalid(String),
    #[error("MIDI exceeds safety limit: {0}")]
    Limit(String),
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ImportedNote {
    pub id: NoteId,
    pub midi: u8,
    pub velocity: u8,
    pub source: SourceRef,
    pub start: f64,
    pub end: f64,
    pub sounding_end: f64,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TrackInfo {
    pub index: u16,
    pub name: String,
    pub programs: Vec<u8>,
    pub note_count: usize,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ImportedMidi {
    pub notes: Vec<ImportedNote>,
    pub tracks: Vec<TrackInfo>,
    pub tempos: Vec<Change<u32>>,
    pub time_signatures: Vec<Change<TimeSignature>>,
    pub keys: Vec<Change<KeySignature>>,
    pub warnings: Vec<Warning>,
    pub source_ppq: Option<u16>,
}
impl ImportedMidi {
    pub fn seconds_at(&self, tick: f64) -> f64 {
        let mut seconds = 0.0;
        let mut previous = 0.0;
        let mut tempo = 500_000;
        for change in &self.tempos {
            let at = f64::from(change.tick);
            if at > tick {
                break;
            }
            seconds +=
                (at - previous) * f64::from(tempo) / 1_000_000.0 / f64::from(TICKS_PER_QUARTER);
            previous = at;
            tempo = change.value;
        }
        seconds + (tick - previous) * f64::from(tempo) / 1_000_000.0 / f64::from(TICKS_PER_QUARTER)
    }
}
pub fn load(path: &Path) -> Result<ImportedMidi, ImportError> {
    let f = fs::File::open(path)?;
    let metadata = f.metadata()?;
    if !metadata.is_file() {
        return Err(ImportError::Invalid(
            "Choose a regular MIDI file, not a device, directory or pipe".into(),
        ));
    }
    if metadata.len() > MAX_BYTES as u64 {
        return Err(ImportError::Limit("file is larger than 16 MiB".into()));
    }
    let mut data = Vec::new();
    f.take(MAX_BYTES as u64 + 1).read_to_end(&mut data)?;
    parse(&data)
}
#[derive(Clone, Copy)]
struct RawEvent<'a> {
    tick: u64,
    track: u16,
    event: u32,
    kind: TrackEventKind<'a>,
}
pub fn parse(data: &[u8]) -> Result<ImportedMidi, ImportError> {
    if data.len() > MAX_BYTES {
        return Err(ImportError::Limit("file is larger than 16 MiB".into()));
    }
    // Walk chunk envelopes before midly allocates event vectors. This bounds a malicious
    // dense track (at least one delta byte and one status/data byte per event).
    if data.len() < 14 || &data[..4] != b"MThd" {
        return Err(ImportError::Invalid("Missing SMF header".into()));
    }
    let header_len = u32::from_be_bytes(data[4..8].try_into().unwrap()) as usize;
    let mut cursor = 8usize
        .checked_add(header_len)
        .ok_or_else(|| ImportError::Invalid("Header overflow".into()))?;
    let mut total_track_bytes = 0usize;
    while cursor < data.len() {
        if cursor + 8 > data.len() {
            return Err(ImportError::Invalid("Truncated chunk header".into()));
        }
        let len = u32::from_be_bytes(data[cursor + 4..cursor + 8].try_into().unwrap()) as usize;
        let end = cursor
            .checked_add(8)
            .and_then(|n| n.checked_add(len))
            .ok_or_else(|| ImportError::Invalid("Chunk overflow".into()))?;
        if end > data.len() {
            return Err(ImportError::Invalid("Truncated MIDI track".into()));
        }
        if &data[cursor..cursor + 4] == b"MTrk" {
            total_track_bytes += len;
        }
        cursor = end;
    }
    if total_track_bytes > 4 * MAX_EVENTS {
        return Err(ImportError::Limit(
            "track data exceeds 2 MiB; split this score into smaller files".into(),
        ));
    }
    let smf = Smf::parse(data).map_err(|e| ImportError::Invalid(e.to_string()))?;
    if smf.header.format == Format::Sequential {
        return Err(ImportError::Invalid(
            "SMF type 2 contains independent songs; export each song as type 0 or 1 first".into(),
        ));
    }
    if smf.tracks.len() > 128 {
        return Err(ImportError::Limit("at most 128 tracks".into()));
    }
    let mut events = Vec::new();
    let mut tracks = Vec::new();
    for (track, raw) in smf.tracks.iter().enumerate() {
        let mut tick = 0u64;
        let mut info = TrackInfo {
            index: track as u16,
            name: format!("Track {}", track + 1),
            programs: vec![],
            note_count: 0,
        };
        for (event, e) in raw.iter().enumerate() {
            tick = tick
                .checked_add(u64::from(e.delta.as_int()))
                .ok_or_else(|| ImportError::Limit("tick overflow".into()))?;
            if events.len() >= MAX_EVENTS {
                return Err(ImportError::Limit("at most 500,000 MIDI events".into()));
            }
            match e.kind {
                TrackEventKind::Meta(MetaMessage::TrackName(name)) => {
                    info.name = String::from_utf8_lossy(name)
                        .chars()
                        .filter(|c| !c.is_control())
                        .take(120)
                        .collect();
                }
                TrackEventKind::Midi {
                    message: MidiMessage::ProgramChange { program },
                    ..
                } if !info.programs.contains(&program.as_int()) => {
                    info.programs.push(program.as_int());
                }
                _ => {}
            }
            events.push(RawEvent {
                tick,
                track: track as u16,
                event: event as u32,
                kind: e.kind,
            });
        }
        tracks.push(info);
    }
    events.sort_by_key(|e| (e.tick, e.track, e.event));
    let mut tempos_raw = vec![(0u64, 500_000u32)];
    for e in &events {
        if let TrackEventKind::Meta(MetaMessage::Tempo(t)) = e.kind {
            if t.as_int() == 0 {
                return Err(ImportError::Invalid(
                    "Tempo must be greater than zero".into(),
                ));
            }
            tempos_raw.push((e.tick, t.as_int()));
        }
    }
    tempos_raw.sort_by_key(|t| t.0);
    let source_ppq = match smf.header.timing {
        Timing::Metrical(ppq) if ppq.as_int() > 0 => Some(ppq.as_int()),
        Timing::Metrical(_) => {
            return Err(ImportError::Invalid("MIDI PPQ must be positive".into()));
        }
        _ => None,
    };
    // Precompute cumulative musical time once; SMPTE input with many tempo changes
    // must not rescan the tempo map for every note event.
    let mut segments = Vec::new();
    if let Timing::Timecode(fps, subframes) = smf.header.timing {
        if subframes == 0 {
            return Err(ImportError::Invalid(
                "SMPTE subframes must be positive".into(),
            ));
        }
        let rate = f64::from(fps.as_f32()) * f64::from(subframes);
        let mut previous = 0u64;
        let mut tempo = 500_000;
        let mut score_tick = 0.0;
        for &(at, next) in &tempos_raw {
            score_tick += (at - previous) as f64 / rate * 1_000_000.0 / f64::from(tempo)
                * f64::from(TICKS_PER_QUARTER);
            segments.push((at, next, score_tick));
            previous = at;
            tempo = next;
        }
    }
    let ticks_to_score = |raw: u64| -> f64 {
        match smf.header.timing {
            Timing::Metrical(ppq) => {
                raw as f64 * f64::from(TICKS_PER_QUARTER) / f64::from(ppq.as_int())
            }
            Timing::Timecode(fps, subframes) => {
                let index = segments.partition_point(|s| s.0 <= raw).saturating_sub(1);
                let (at, tempo, musical) = segments[index];
                musical
                    + (raw - at) as f64 / (f64::from(fps.as_f32()) * f64::from(subframes))
                        * 1_000_000.0
                        / f64::from(tempo)
                        * f64::from(TICKS_PER_QUARTER)
            }
        }
    };
    let last_raw = events.last().map(|e| e.tick).unwrap_or(0);
    let last_tick = ticks_to_score(last_raw);
    if !last_tick.is_finite() || last_tick > MAX_QUARTERS * f64::from(TICKS_PER_QUARTER) {
        return Err(ImportError::Limit(
            "invalid timing resolution or score exceeds 20,000 quarters".into(),
        ));
    }
    let mut result = ImportedMidi {
        notes: vec![],
        tracks,
        tempos: vec![],
        time_signatures: vec![],
        keys: vec![],
        warnings: vec![],
        source_ppq,
    };
    let mut active: BTreeMap<(u8, u8), VecDeque<usize>> = BTreeMap::new();
    let mut pedal = [false; 16];
    let mut sustained: [Vec<usize>; 16] = std::array::from_fn(|_| Vec::new());
    let mut orphan_count = 0;
    let mut overlap_count = 0;
    for e in &events {
        let at = ticks_to_score(e.tick);
        match e.kind {
            TrackEventKind::Midi { channel, message } => {
                let ch = channel.as_int();
                match message {
                    MidiMessage::NoteOn { key, vel } if vel.as_int() > 0 => {
                        if result.notes.len() >= MAX_NOTES {
                            return Err(ImportError::Limit("at most 50,000 notes".into()));
                        }
                        let queue = active.entry((ch, key.as_int())).or_default();
                        if !queue.is_empty() {
                            overlap_count += 1;
                        }
                        let i = result.notes.len();
                        queue.push_back(i);
                        result.notes.push(ImportedNote {
                            id: NoteId(i as u32),
                            midi: key.as_int(),
                            velocity: vel.as_int(),
                            source: SourceRef {
                                track: e.track,
                                event: e.event,
                                channel: ch,
                            },
                            start: at,
                            end: last_tick.max(at + 60.0),
                            sounding_end: last_tick.max(at + 60.0),
                        });
                        result.tracks[e.track as usize].note_count += 1;
                    }
                    MidiMessage::NoteOff { key, .. } | MidiMessage::NoteOn { key, .. } => {
                        if let Some(i) = active
                            .get_mut(&(ch, key.as_int()))
                            .and_then(VecDeque::pop_front)
                        {
                            result.notes[i].end = at;
                            result.notes[i].sounding_end = at;
                            if pedal[ch as usize] {
                                sustained[ch as usize].push(i);
                            }
                        } else {
                            orphan_count += 1;
                        }
                    }
                    MidiMessage::Controller { controller, value } if controller.as_int() == 64 => {
                        let down = value.as_int() >= 64;
                        if !down {
                            for i in sustained[ch as usize].drain(..) {
                                result.notes[i].sounding_end = at;
                            }
                        }
                        pedal[ch as usize] = down;
                    }
                    MidiMessage::Controller { controller, .. }
                        if [120, 123].contains(&controller.as_int()) =>
                    {
                        for ((channel, _), queue) in &mut active {
                            if *channel == ch {
                                for i in queue.drain(..) {
                                    result.notes[i].end = at;
                                    result.notes[i].sounding_end = at;
                                }
                            }
                        }
                        for i in sustained[ch as usize].drain(..) {
                            result.notes[i].sounding_end = at;
                        }
                    }
                    _ => {}
                }
            }
            TrackEventKind::Meta(meta) => match meta {
                MetaMessage::Tempo(t) => result.tempos.push(Change {
                    tick: at.round() as u32,
                    value: t.as_int(),
                    origin: Origin::Extracted,
                }),
                MetaMessage::TimeSignature(n, d, _, _) => {
                    let denom = 1u8.checked_shl(u32::from(d)).ok_or_else(|| {
                        ImportError::Invalid("Time signature denominator is too large".into())
                    })?;
                    let ts = TimeSignature {
                        numerator: n,
                        denominator: denom,
                    };
                    ts.ticks()
                        .map_err(|e| ImportError::Invalid(e.to_string()))?;
                    result.time_signatures.push(Change {
                        tick: at.round() as u32,
                        value: ts,
                        origin: Origin::Extracted,
                    });
                }
                MetaMessage::KeySignature(fifths, minor) => {
                    if !(-7..=7).contains(&fifths) {
                        return Err(ImportError::Invalid(
                            "Key signature must contain −7 to 7 fifths".into(),
                        ));
                    }
                    result.keys.push(Change {
                        tick: at.round() as u32,
                        value: KeySignature { fifths, minor },
                        origin: Origin::Extracted,
                    });
                }
                _ => {}
            },
            _ => {}
        }
    }
    let unclosed = active.values().map(VecDeque::len).sum::<usize>();
    for queue in active.values() {
        for &i in queue {
            result.notes[i].end = last_tick.max(result.notes[i].start + 60.0);
            result.notes[i].sounding_end = result.notes[i].end;
        }
    }
    for queue in sustained {
        for i in queue {
            result.notes[i].sounding_end = last_tick.max(result.notes[i].end);
        }
    }
    if unclosed > 0 {
        result.warnings.push(Warning::new("missing-note-off",format!("{unclosed} notes had no release event; their ends were inferred from the file ending.")));
    }
    if orphan_count > 0 {
        result.warnings.push(Warning::new(
            "orphan-note-off",
            format!("{orphan_count} release events had no matching note-on."),
        ));
    }
    if overlap_count > 0 {
        result.warnings.push(Warning::new("overlapping-pitch",format!("{overlap_count} repeated pitches overlapped on the same MIDI channel. Releases were paired in recording order; please check durations.")));
    }
    if result.tempos.first().is_none_or(|c| c.tick != 0) {
        result.tempos.insert(
            0,
            Change {
                tick: 0,
                value: 500_000,
                origin: Origin::Inferred,
            },
        );
    }
    if result.time_signatures.first().is_none_or(|c| c.tick != 0) {
        result.time_signatures.insert(
            0,
            Change {
                tick: 0,
                value: TimeSignature::default(),
                origin: Origin::Inferred,
            },
        );
        result.warnings.push(Warning::new(
            "inferred-meter",
            "No initial time signature was recorded; 4/4 was assumed.",
        ));
    }
    if result.keys.first().is_none_or(|c| c.tick != 0) {
        result.keys.insert(
            0,
            Change {
                tick: 0,
                value: KeySignature::default(),
                origin: Origin::Inferred,
            },
        );
        result.warnings.push(Warning::new("inferred-key","No initial key signature was recorded. C major and sharp spellings are provisional; choose a key if needed."));
    }
    dedup_changes(&mut result.tempos, &mut result.warnings, "tempo");
    dedup_changes(
        &mut result.time_signatures,
        &mut result.warnings,
        "time signature",
    );
    dedup_changes(&mut result.keys, &mut result.warnings, "key signature");
    if result.notes.is_empty() {
        return Err(ImportError::Invalid(
            "This file contains no pitched note events".into(),
        ));
    }
    if result.notes.iter().any(|n| n.source.channel == 9) {
        result.warnings.push(Warning::new("percussion-channel","Channel 10 contains percussion. These events are retained as pitches; deselect that track for a piano score."));
    }
    Ok(result)
}
fn dedup_changes<T: Clone + PartialEq>(
    changes: &mut Vec<Change<T>>,
    warnings: &mut Vec<Warning>,
    name: &str,
) {
    let mut clean: Vec<Change<T>> = vec![];
    for change in changes.drain(..) {
        if let Some(last) = clean.last_mut()
            && last.tick == change.tick
        {
            if last.value != change.value {
                warnings.push(Warning::new(
                    "conflicting-metadata",
                    format!(
                        "Conflicting {name} events at tick {}; the last event was used.",
                        change.tick
                    ),
                ));
            }
            *last = change;
            continue;
        }
        clean.push(change);
    }
    *changes = clean;
}
#[cfg(test)]
mod tests {
    use super::*;
    fn smf(track: &[u8]) -> Vec<u8> {
        let mut b = b"MThd\0\0\0\x06\0\0\0\x01\x01\xe0MTrk".to_vec();
        b.extend((track.len() as u32).to_be_bytes());
        b.extend(track);
        b
    }
    #[test]
    fn running_status_sustain_and_tempo_map() {
        let b = smf(&[
            0, 0x90, 60, 100, 0x81, 0x70, 0xb0, 64, 127, 0, 0x80, 60, 0, 0x81, 0x70, 0xb0, 64, 0,
            0, 0xff, 0x2f, 0,
        ]);
        let m = parse(&b).unwrap();
        assert_eq!(m.notes.len(), 1);
        assert_eq!(m.notes[0].end, 480.0);
        assert_eq!(m.notes[0].sounding_end, 960.0);
        assert!((m.seconds_at(960.0) - 0.5).abs() < 1e-9);
        let running = smf(&[
            0, 0x90, 60, 100, 0, 64, 100, 0x83, 0x60, 60, 0, 0, 64, 0, 0, 0xff, 0x2f, 0,
        ]);
        assert_eq!(parse(&running).unwrap().notes.len(), 2);
    }
    #[test]
    fn overlapping_notes_are_preserved_and_reported() {
        let m = parse(&smf(&[
            0, 0x90, 60, 100, 10, 60, 100, 10, 0x80, 60, 0, 10, 60, 0, 0, 0xff, 0x2f, 0,
        ]))
        .unwrap();
        assert_eq!(m.notes.len(), 2);
        assert!(m.warnings.iter().any(|w| w.code == "overlapping-pitch"));
        assert_eq!(m.notes[0].end, 40.0);
        assert_eq!(m.notes[1].end, 60.0);
    }
    #[test]
    fn malformed_is_an_error() {
        assert!(parse(b"not midi").is_err());
        assert!(parse(&smf(&[0, 0x90, 60])).is_err());
    }
    #[test]
    fn smpte_timing_integrates_tempo_changes() {
        let mut bytes = smf(&[
            0, 0x90, 60, 100, 0x83, 0x74, 0xff, 0x51, 3, 15, 66, 64, 0x83, 0x74, 0x80, 60, 0, 0,
            0xff, 0x2f, 0,
        ]);
        // -25 frames/second * 40 subframes = 1,000 ticks/second.
        bytes[12] = 0xe7;
        bytes[13] = 40;
        let input = parse(&bytes).unwrap();
        assert_eq!(input.source_ppq, None);
        assert_eq!(input.notes[0].end, 1440.0);
        assert!((input.seconds_at(1440.0) - 1.0).abs() < 1e-9);
    }
    #[test]
    fn oversized_and_invalid_chunk_envelopes_fail_before_event_allocation() {
        assert!(matches!(
            parse(&vec![0; MAX_BYTES + 1]),
            Err(ImportError::Limit(_))
        ));
        let mut bytes = smf(&[0, 0xff, 0x2f, 0]);
        bytes[18..22].copy_from_slice(&u32::MAX.to_be_bytes());
        assert!(parse(&bytes).is_err());
    }
}
