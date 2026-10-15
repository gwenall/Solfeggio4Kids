//! Deterministic quantization, staff assignment and interval-coloured polyphonic reconstruction.
//! Inferences are reported; source note identities survive splitting and ties.
use configuration::{
    HandAssignment, Quantization, ScoreMode, Settings, music_core_clef::ClefChoice,
};
use midi_import::{ImportedMidi, ImportedNote};
use music_core::*;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use thiserror::Error;

const MAX_VOICES: usize = 32;
const MAX_MEASURES: usize = 4096;
const MAX_NOTATED_ITEMS: usize = 200_000;
#[derive(Debug, Error)]
#[error("Transcription: {0}")]
pub struct TranscriptionError(pub String);
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Options {
    /// Optional per-song title; empty values fall back to the source filename.
    pub title: Option<String>,
    /// Empty means all tracks. Manual corrections address stable MIDI note-on IDs.
    pub tracks: Vec<u16>,
    pub assignments: BTreeMap<NoteId, Assignment>,
    /// Written lengths replace automatic end timing, preserving quantized starts.
    /// One correction applies to every tied fragment of the source MIDI note.
    pub durations: BTreeMap<NoteId, NoteDuration>,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum NoteValue {
    Whole,
    Half,
    Quarter,
    Eighth,
    Sixteenth,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NoteDuration {
    pub value: NoteValue,
    #[serde(default)]
    pub dots: u8,
}
impl NoteDuration {
    fn ticks(self) -> Result<u32, TranscriptionError> {
        Duration {
            denominator: match self.value {
                NoteValue::Whole => 1,
                NoteValue::Half => 2,
                NoteValue::Quarter => 4,
                NoteValue::Eighth => 8,
                NoteValue::Sixteenth => 16,
            },
            dots: self.dots,
            tuplet: None,
        }
        .ticks()
        .map_err(|_| TranscriptionError("Manual duration must have zero, one or two dots".into()))
    }
}
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Assignment {
    pub hand: Option<Hand>,
    pub voice: Option<VoiceId>,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TimingPreview {
    pub id: NoteId,
    pub midi: u8,
    pub track: u16,
    pub original_start: f64,
    pub original_end: f64,
    pub start: u32,
    pub end: u32,
    pub hand: Option<Hand>,
    pub voice: VoiceId,
    pub origin: Origin,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TranscriptionResult {
    pub score: Score,
    pub timing: Vec<TimingPreview>,
}
#[derive(Clone)]
struct Quantized {
    note: ImportedNote,
    start: u32,
    end: u32,
    hand: Option<Hand>,
    voice: VoiceId,
    origin: Origin,
}
fn snap(value: f64, setting: Quantization) -> f64 {
    let grids: &[f64] = match setting {
        Quantization::Quarter => &[960.0],
        Quantization::Eighth => &[480.0],
        Quantization::Sixteenth => &[240.0],
        Quantization::ThirtySecond => &[120.0],
        Quantization::Triplet => &[320.0],
        Quantization::Auto => &[240.0, 320.0, 160.0],
    };
    grids
        .iter()
        .map(|grid| (value / grid).round() * grid)
        .min_by(|a, b| (value - a).abs().total_cmp(&(value - b).abs()))
        .unwrap_or(value)
}
fn quantize(value: f64, setting: Quantization, strength: f64) -> u32 {
    // Twenty score ticks is the finest exact representable subdivision used here.
    ((value + (snap(value, setting) - value) * strength) / 20.0)
        .round()
        .max(0.0) as u32
        * 20
}
pub fn transcribe(
    midi: &ImportedMidi,
    settings: &Settings,
    options: &Options,
    title: &str,
) -> Result<TranscriptionResult, TranscriptionError> {
    if options
        .title
        .as_ref()
        .is_some_and(|title| title.chars().count() > 160 || title.chars().any(char::is_control))
    {
        return Err(TranscriptionError(
            "Score title must contain at most 160 printable characters".into(),
        ));
    }
    settings
        .validate()
        .map_err(|e| TranscriptionError(e.to_string()))?;
    for track in &options.tracks {
        if !midi.tracks.iter().any(|t| t.index == *track) {
            return Err(TranscriptionError(format!(
                "Selected track {track} does not exist"
            )));
        }
    }
    let known_ids: BTreeSet<_> = midi.notes.iter().map(|n| n.id).collect();
    for (id, a) in &options.assignments {
        if !known_ids.contains(id) {
            return Err(TranscriptionError(format!(
                "Correction refers to unknown note {}",
                id.0
            )));
        }
        if a.voice
            .is_some_and(|v| v.0 == 0 || v.0 as usize > MAX_VOICES)
        {
            return Err(TranscriptionError(
                "Manual voice must be between 1 and 32".into(),
            ));
        }
    }
    for (id, duration) in &options.durations {
        if !known_ids.contains(id) {
            return Err(TranscriptionError(format!(
                "Duration correction refers to unknown note {}",
                id.0
            )));
        }
        duration.ticks()?;
    }
    let mut warnings = midi.warnings.clone();
    let mut short = vec![];
    let mut shortened = vec![];
    let mut notes = Vec::new();
    for note in &midi.notes {
        if !options.tracks.is_empty() && !options.tracks.contains(&note.source.track) {
            continue;
        }
        let start = quantize(
            note.start,
            settings.transcription.quantization,
            settings.transcription.strength,
        );
        let original_end = if settings.transcription.use_sustain {
            note.sounding_end
        } else {
            note.end
        };
        let mut end = if let Some(duration) = options.durations.get(&note.id) {
            let end = start.checked_add(duration.ticks()?).ok_or_else(|| {
                TranscriptionError(format!(
                    "Duration correction overflows timing for note {}",
                    note.id.0
                ))
            })?;
            if end
                < quantize(
                    original_end,
                    settings.transcription.quantization,
                    settings.transcription.strength,
                )
            {
                shortened.push(note.id);
            }
            end
        } else {
            quantize(
                original_end,
                settings.transcription.quantization,
                settings.transcription.strength,
            )
        };
        if end <= start {
            end = start + 60;
            short.push(note.id);
        }
        notes.push(Quantized {
            note: note.clone(),
            start,
            end,
            hand: None,
            voice: VoiceId(1),
            origin: Origin::Inferred,
        });
    }
    if notes.is_empty() {
        return Err(TranscriptionError(
            "The selected tracks contain no notes".into(),
        ));
    }
    if !short.is_empty() {
        warnings.push(Warning::new("short-note","Some notes became too short after quantization. They were retained as 64th notes; review their timing.").for_notes(short));
    }
    if !shortened.is_empty() {
        warnings.push(Warning::new("shortened-duration", "Some manual durations are shorter than the automatically quantized notes. Following notes keep their start times; any gap is written as a rest.").for_notes(shortened));
    }
    if settings.transcription.strength < 1.0 {
        warnings.push(Warning::new("partial-quantization","Partial quantization retains performance timing to a 1/48-quarter grid. Very small tuplets may appear; full strength is usually easier to read."));
    }
    if notes.iter().any(|n| n.note.midi < 21 || n.note.midi > 108) {
        warnings.push(Warning::new("outside-piano","Some pitches are outside A0–C8. Configured octave shapes still apply; unmapped octaves use the explicit fallback shape."));
    }
    notes.sort_by_key(|n| (n.start, std::cmp::Reverse(n.end), n.note.midi, n.note.id));
    let nonempty: BTreeSet<_> = notes.iter().map(|n| n.note.source.track).collect();
    let min = notes.iter().map(|n| n.note.midi).min().unwrap_or(60);
    let max = notes.iter().map(|n| n.note.midi).max().unwrap_or(60);
    let grand = match settings.notation.score_mode {
        ScoreMode::Single => false,
        ScoreMode::Grand => true,
        ScoreMode::Auto => {
            nonempty.len() > 1
                || (max - min > 19 && notes.windows(2).any(|w| w[0].end > w[1].start))
                || options
                    .assignments
                    .values()
                    .any(|a| a.hand == Some(Hand::Left))
        }
    };
    let mut explicit: BTreeMap<u16, Hand> = BTreeMap::new();
    if let Some(track) = settings.transcription.left_track {
        explicit.insert(track, Hand::Left);
    }
    if let Some(track) = settings.transcription.right_track {
        explicit.insert(track, Hand::Right);
    }
    if grand && settings.transcription.hand_assignment != HandAssignment::Heuristic {
        for track in &midi.tracks {
            let name = track.name.to_lowercase();
            if ["left", "gauche", "lh", "bass"]
                .iter()
                .any(|x| name.contains(x))
            {
                explicit.entry(track.index).or_insert(Hand::Left);
            }
            if ["right", "droite", "rh", "treble"]
                .iter()
                .any(|x| name.contains(x))
            {
                explicit.entry(track.index).or_insert(Hand::Right);
            }
        }
        if settings.transcription.hand_assignment == HandAssignment::Tracks
            && explicit.len() < nonempty.len()
        {
            if nonempty.len() != 2 {
                return Err(TranscriptionError("Track hand assignment needs two note tracks or explicit left/right track settings".into()));
            }
            let mut medians: Vec<_> = nonempty
                .iter()
                .map(|track| {
                    let mut pitches: Vec<_> = notes
                        .iter()
                        .filter(|n| n.note.source.track == *track)
                        .map(|n| n.note.midi)
                        .collect();
                    pitches.sort();
                    (*track, pitches[pitches.len() / 2])
                })
                .collect();
            medians.sort_by_key(|t| t.1);
            explicit.entry(medians[0].0).or_insert(Hand::Left);
            explicit.entry(medians[1].0).or_insert(Hand::Right);
            warnings.push(Warning::new("track-hand-inference","Unnamed tracks were assigned by their median pitch. Review which track belongs to each hand."));
        }
    }
    let mut centroids = [
        f64::from(settings.transcription.split_midi_note) - 12.0,
        f64::from(settings.transcription.split_midi_note) + 12.0,
    ];
    let mut used_heuristic = false;
    if grand {
        let mut i = 0;
        while i < notes.len() {
            let mut j = i + 1;
            while j < notes.len() && notes[j].start == notes[i].start {
                j += 1;
            }
            let mut pitches: Vec<_> = notes[i..j].iter().map(|n| n.note.midi).collect();
            pitches.sort();
            let gap = pitches
                .windows(2)
                .filter(|w| w[1] - w[0] >= 5)
                .max_by_key(|w| w[1] - w[0])
                .map(|w| (f64::from(w[0]) + f64::from(w[1])) / 2.0);
            let mut sums = [0.0; 2];
            let mut counts = [0u32; 2];
            for n in &mut notes[i..j] {
                let correction = options.assignments.get(&n.note.id).and_then(|a| a.hand);
                let (hand, origin) = if let Some(hand) = correction {
                    (hand, Origin::User)
                } else if let Some(&hand) = explicit.get(&n.note.source.track) {
                    (
                        hand,
                        if Some(n.note.source.track) == settings.transcription.left_track
                            || Some(n.note.source.track) == settings.transcription.right_track
                        {
                            Origin::User
                        } else {
                            Origin::Inferred
                        },
                    )
                } else {
                    used_heuristic = true;
                    let p = f64::from(n.note.midi);
                    let left = gap
                        .map(|g| p < g)
                        .unwrap_or_else(|| (p - centroids[0]).abs() < (p - centroids[1]).abs());
                    (
                        if left { Hand::Left } else { Hand::Right },
                        Origin::Inferred,
                    )
                };
                n.hand = Some(hand);
                n.origin = origin;
                let idx = if hand == Hand::Left { 0 } else { 1 };
                sums[idx] += f64::from(n.note.midi);
                counts[idx] += 1;
            }
            for k in 0..2 {
                if counts[k] > 0 {
                    centroids[k] = 0.7 * centroids[k] + 0.3 * sums[k] / f64::from(counts[k]);
                }
            }
            i = j;
        }
        if used_heuristic {
            warnings.push(Warning::new("hand-inference","Hand assignments use simultaneous pitch groups and melodic continuity. Crossing hands and wide chords may need correction in the note inspector."));
        }
    }
    if grand && !used_heuristic && notes.iter().any(|n| n.origin == Origin::Inferred) {
        warnings.push(Warning::new("track-hand-inference", "Hands follow MIDI track names or relative track ranges. MIDI does not encode hand identity; review crossing passages if needed."));
    }
    let end = notes.iter().map(|n| n.end).max().unwrap_or(0);
    let templates = measure_templates(midi, end, settings, &mut warnings)?;
    let hands: Vec<_> = if grand {
        vec![Some(Hand::Right), Some(Hand::Left)]
    } else {
        vec![None]
    };
    let mut staves = vec![];
    let mut notation_budget = 0usize;
    for (staff_id, hand) in hands.into_iter().enumerate() {
        let indices: Vec<usize> = notes
            .iter()
            .enumerate()
            .filter(|(_, n)| n.hand == hand)
            .map(|(i, _)| i)
            .collect();
        let mut groups: BTreeMap<(u32, u32, u8), Vec<usize>> = BTreeMap::new();
        for i in indices {
            let manual_voice = options
                .assignments
                .get(&notes[i].note.id)
                .and_then(|a| a.voice)
                .map(|v| v.0)
                .unwrap_or(0);
            groups
                .entry((notes[i].start, notes[i].end, manual_voice))
                .or_default()
                .push(i);
        }
        let mut occupancy = vec![(0u32, 60.0f64); MAX_VOICES];
        let mut lanes: BTreeMap<u8, Vec<Vec<usize>>> = BTreeMap::new();
        let mut ordered_groups: Vec<_> = groups.into_iter().collect();
        ordered_groups.sort_by_key(|((start, end, manual), _)| {
            (*start, *manual == 0, std::cmp::Reverse(*end), *manual)
        });
        for ((start, finish, manual), group) in ordered_groups {
            let mean = group
                .iter()
                .map(|&i| f64::from(notes[i].note.midi))
                .sum::<f64>()
                / group.len() as f64;
            let lane = if manual > 0 {
                let lane = manual as usize - 1;
                if occupancy[lane].0 > start {
                    return Err(TranscriptionError(format!(
                        "Manual voice {manual} contains overlapping notes with different durations at tick {start}; choose another voice"
                    )));
                }
                lane
            } else {
                (0..MAX_VOICES)
                    .filter(|&i| occupancy[i].0 <= start)
                    .min_by(|&a, &b| {
                        let cost = |i: usize| {
                            if lanes.contains_key(&(i as u8)) {
                                (occupancy[i].1 - mean).abs()
                            } else {
                                24.0 + i as f64
                            }
                        };
                        cost(a).total_cmp(&cost(b))
                    })
                    .ok_or_else(|| {
                        TranscriptionError(
                            "More than 32 simultaneous voices; split or simplify the input tracks"
                                .into(),
                        )
                    })?
            };
            occupancy[lane] = (finish, mean);
            for &i in &group {
                notes[i].voice = VoiceId(lane as u8 + 1);
            }
            lanes.entry(lane as u8).or_default().push(group);
        }
        if lanes.is_empty() {
            lanes.insert(0, vec![]);
        }
        let mut measures = templates.clone();
        for measure in &mut measures {
            for (&lane, groups) in &lanes {
                let mut events = vec![];
                let mut cursor = measure.start;
                let boundary = measure.start + measure.length;
                let first_group =
                    groups.partition_point(|group| notes[group[0]].end <= measure.start);
                for group in groups
                    .iter()
                    .skip(first_group)
                    .take_while(|group| notes[group[0]].start < boundary)
                {
                    let first = &notes[group[0]];
                    if first.end <= measure.start || first.start >= boundary {
                        continue;
                    }
                    let begin = first.start.max(measure.start);
                    let finish = first.end.min(boundary);
                    append_interval(
                        &mut events,
                        cursor,
                        begin,
                        measure,
                        None,
                        &mut notation_budget,
                    )?;
                    let chord: Vec<_> = group.iter().map(|&i| &notes[i]).collect();
                    append_interval(
                        &mut events,
                        begin,
                        finish,
                        measure,
                        Some(&chord),
                        &mut notation_budget,
                    )?;
                    cursor = finish;
                }
                append_interval(
                    &mut events,
                    cursor,
                    boundary,
                    measure,
                    None,
                    &mut notation_budget,
                )?;
                assign_beams(&mut events, measure.time);
                measure.voices.push(Voice {
                    id: VoiceId(lane + 1),
                    events,
                });
            }
        }
        let clef = if grand {
            if hand == Some(Hand::Left) {
                Clef::Bass
            } else {
                Clef::Treble
            }
        } else {
            match settings.notation.single_clef {
                ClefChoice::Treble => Clef::Treble,
                ClefChoice::Bass => Clef::Bass,
            }
        };
        staves.push(Staff {
            id: staff_id as u8,
            clef,
            hand,
            measures,
        });
    }
    if staves
        .iter()
        .any(|s| s.measures.first().is_some_and(|m| m.voices.len() > 4))
    {
        warnings.push(Warning::new("many-voices","This score needs more than four voices on a staff. All notes are retained, but selecting fewer tracks or correcting assignments may improve readability."));
    }
    let timing = notes
        .iter()
        .map(|n| TimingPreview {
            id: n.note.id,
            midi: n.note.midi,
            track: n.note.source.track,
            original_start: n.note.start,
            original_end: n.note.end,
            start: n.start,
            end: n.end,
            hand: n.hand,
            voice: n.voice,
            origin: n.origin,
        })
        .collect();
    let score = Score {
        title: options
            .title
            .as_deref()
            .map(str::trim)
            .filter(|title| !title.is_empty())
            .unwrap_or(title)
            .chars()
            .filter(|c| !c.is_control())
            .take(160)
            .collect(),
        parts: vec![Part {
            name: if grand {
                "Piano".into()
            } else {
                "Melody".into()
            },
            staves,
        }],
        tempos: midi.tempos.clone(),
        warnings,
        assignment_origin: if options.assignments.is_empty() {
            Origin::Inferred
        } else {
            Origin::User
        },
    };
    score
        .validate()
        .map_err(|e| TranscriptionError(e.to_string()))?;
    Ok(TranscriptionResult { score, timing })
}
fn measure_templates(
    midi: &ImportedMidi,
    end: u32,
    settings: &Settings,
    warnings: &mut Vec<Warning>,
) -> Result<Vec<Measure>, TranscriptionError> {
    let mut measures = vec![];
    let mut at = 0u32;
    while at < end {
        if measures.len() >= MAX_MEASURES {
            return Err(TranscriptionError(
                "Score exceeds 4,096 measures; select a shorter piece".into(),
            ));
        }
        let time_index = midi.time_signatures.partition_point(|c| c.tick <= at);
        let key_index = midi.keys.partition_point(|c| c.tick <= at);
        let time = time_index
            .checked_sub(1)
            .and_then(|i| midi.time_signatures.get(i))
            .map(|c| c.value)
            .unwrap_or_default();
        let mut key = key_index
            .checked_sub(1)
            .and_then(|i| midi.keys.get(i))
            .map(|c| c.value)
            .unwrap_or_default();
        if let Some(fifths) = settings.notation.key_override {
            key = KeySignature {
                fifths,
                minor: false,
            };
        }
        let expected = time
            .ticks()
            .map_err(|e| TranscriptionError(e.to_string()))?;
        let next_change = midi
            .time_signatures
            .get(time_index)
            .map(|c| c.tick)
            .unwrap_or(u32::MAX)
            .min(midi.keys.get(key_index).map(|c| c.tick).unwrap_or(u32::MAX));
        let length = expected.min(next_change - at);
        if !length.is_multiple_of(20) {
            return Err(TranscriptionError(format!(
                "A signature change at tick {next_change} lies outside the supported rhythmic grid. Re-export with aligned signatures."
            )));
        }
        if length < expected {
            warnings.push(Warning::new("partial-measure",format!("A signature change creates a partial measure at bar {}. Please check the source timing.",measures.len()+1)));
        }
        measures.push(Measure {
            number: measures.len() as u32 + 1,
            start: at,
            length,
            time,
            key,
            voices: vec![],
        });
        at += length;
    }
    Ok(measures)
}
fn durations() -> Vec<(u32, Duration)> {
    let mut values = vec![];
    for denominator in [1, 2, 4, 8, 16, 32, 64] {
        for dots in 0..=2 {
            let d = Duration {
                denominator,
                dots,
                tuplet: None,
            };
            if let Ok(t) = d.ticks()
                && t.is_multiple_of(20)
            {
                values.push((t, d));
            }
        }
        for (actual, normal) in [(3, 2), (3, 1)] {
            let d = Duration {
                denominator,
                dots: 0,
                tuplet: Some(Tuplet { actual, normal }),
            };
            if let Ok(t) = d.ticks() {
                values.push((t, d));
            }
        }
    }
    values.sort_by_key(|(ticks, d)| (std::cmp::Reverse(*ticks), d.tuplet.is_some(), d.dots));
    values
}
fn append_interval(
    events: &mut Vec<Event>,
    start: u32,
    end: u32,
    measure: &Measure,
    chord: Option<&Vec<&Quantized>>,
    budget: &mut usize,
) -> Result<(), TranscriptionError> {
    if start >= end {
        return Ok(());
    }
    let values = durations();
    let mut at = start;
    let beat = if measure.time.numerator > 3
        && measure.time.numerator.is_multiple_of(3)
        && measure.time.denominator == 8
    {
        1440
    } else {
        TICKS_PER_QUARTER * 4 / u32::from(measure.time.denominator)
    };
    while at < end {
        let remaining = end - at;
        let relative = at - measure.start;
        let limit = if !relative.is_multiple_of(beat) {
            remaining.min(beat - relative % beat)
        } else {
            remaining
        };
        let (ticks,duration)=values.iter().copied().find(|(ticks,_)|*ticks<=limit && (remaining-*ticks!=20 || *ticks==20)).ok_or_else(||TranscriptionError(format!("Cannot represent duration {remaining} at tick {at}; use full quantization strength")))?;
        *budget += chord.map_or(1, |notes| notes.len());
        if *budget > MAX_NOTATED_ITEMS {
            return Err(TranscriptionError("Notation exceeds 200,000 note segments and rests after splitting. Select fewer tracks or a shorter passage.".into()));
        }
        let kind = if let Some(chord) = chord {
            EventKind::Chord(
                chord
                    .iter()
                    .map(|n| Note {
                        id: n.note.id,
                        pitch: Pitch::in_key(n.note.midi, measure.key),
                        velocity: n.note.velocity,
                        source: Some(n.note.source),
                        tie_from: at > n.start,
                        tie_to: at + ticks < n.end,
                    })
                    .collect(),
            )
        } else {
            EventKind::Rest
        };
        events.push(Event {
            offset: at - measure.start,
            duration,
            kind,
            beam: Beam::None,
        });
        at += ticks;
    }
    Ok(())
}
fn assign_beams(events: &mut [Event], time: TimeSignature) {
    let beat = if time.denominator == 8 && time.numerator.is_multiple_of(3) && time.numerator > 3 {
        1440
    } else {
        TICKS_PER_QUARTER * 4 / u32::from(time.denominator)
    };
    let mut i = 0;
    while i < events.len() {
        if events[i].duration.denominator < 8 || !matches!(events[i].kind, EventKind::Chord(_)) {
            i += 1;
            continue;
        }
        let mut j = i + 1;
        while j < events.len()
            && events[j].duration.denominator >= 8
            && matches!(events[j].kind, EventKind::Chord(_))
            && events[j].offset / beat == events[i].offset / beat
            && events[j].duration.tuplet == events[i].duration.tuplet
        {
            j += 1;
        }
        if j - i > 1 {
            events[i].beam = Beam::Begin;
            for e in &mut events[i + 1..j - 1] {
                e.beam = Beam::Continue;
            }
            events[j - 1].beam = Beam::End;
        }
        i = j;
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn midi(notes: &[(u8, u32, u32, u16)]) -> ImportedMidi {
        ImportedMidi {
            notes: notes
                .iter()
                .enumerate()
                .map(|(i, &(midi, start, end, track))| ImportedNote {
                    id: NoteId(i as u32),
                    midi,
                    velocity: 90,
                    source: SourceRef {
                        track,
                        event: i as u32,
                        channel: 0,
                    },
                    start: start as f64,
                    end: end as f64,
                    sounding_end: end as f64,
                })
                .collect(),
            tracks: vec![
                midi_import::TrackInfo {
                    index: 0,
                    name: "Right hand".into(),
                    programs: vec![],
                    note_count: 0,
                },
                midi_import::TrackInfo {
                    index: 1,
                    name: "Left hand".into(),
                    programs: vec![],
                    note_count: 0,
                },
            ],
            tempos: vec![],
            time_signatures: vec![Change {
                tick: 0,
                value: TimeSignature::default(),
                origin: Origin::Extracted,
            }],
            keys: vec![],
            warnings: vec![],
            source_ppq: Some(960),
        }
    }
    #[test]
    fn grand_staff_polyphony_cross_hands_ties_and_preservation() {
        let input = midi(&[
            (60, 0, 4800, 0),
            (64, 0, 960, 0),
            (67, 960, 1920, 0),
            (76, 0, 1920, 1),
            (40, 1920, 3840, 1),
        ]);
        let r = transcribe(&input, &Settings::default(), &Options::default(), "test").unwrap();
        r.score.validate().unwrap();
        assert_eq!(r.score.parts[0].staves.len(), 2);
        assert_eq!(r.timing.len(), 5);
        assert_eq!(
            r.timing.iter().find(|n| n.midi == 76).unwrap().hand,
            Some(Hand::Left)
        );
        let mut ids = BTreeSet::new();
        let mut tied = false;
        for staff in &r.score.parts[0].staves {
            for m in &staff.measures {
                for v in &m.voices {
                    for e in &v.events {
                        if let EventKind::Chord(notes) = &e.kind {
                            for n in notes {
                                ids.insert(n.id);
                                tied |= n.tie_from;
                            }
                        }
                    }
                }
            }
        }
        assert_eq!(ids.len(), 5);
        assert!(tied);
    }
    #[test]
    fn manual_corrections_and_triplets() {
        let input = midi(&[(60, 0, 320, 0), (62, 320, 640, 0), (64, 640, 960, 0)]);
        let mut settings = Settings::default();
        settings.notation.score_mode = ScoreMode::Grand;
        let mut options = Options::default();
        options.assignments.insert(
            NoteId(1),
            Assignment {
                hand: Some(Hand::Left),
                voice: Some(VoiceId(2)),
            },
        );
        let r = transcribe(&input, &settings, &options, "triplets").unwrap();
        assert_eq!(
            r.timing.iter().find(|t| t.id == NoteId(1)).unwrap().voice,
            VoiceId(2)
        );
        assert!(
            r.score.parts[0].staves[0].measures[0]
                .voices
                .iter()
                .flat_map(|v| &v.events)
                .any(|e| e.duration.tuplet.is_some())
        );
    }
    fn note_events(score: &Score, id: NoteId) -> Vec<&Event> {
        score
            .parts
            .iter()
            .flat_map(|p| &p.staves)
            .flat_map(|s| &s.measures)
            .flat_map(|m| &m.voices)
            .flat_map(|v| &v.events)
            .filter(
                |e| matches!(&e.kind, EventKind::Chord(notes) if notes.iter().any(|n| n.id == id)),
            )
            .collect()
    }
    #[test]
    fn half_note_correction_replaces_tied_tuplets_without_changing_flats_or_other_notes() {
        let mut input = midi(&[(70, 0, 1760, 0), (65, 1920, 2880, 0)]);
        input.keys.push(Change {
            tick: 0,
            value: KeySignature {
                fifths: -1,
                minor: false,
            },
            origin: Origin::Extracted,
        });
        let settings = Settings::default();
        let automatic = transcribe(&input, &settings, &Options::default(), "test").unwrap();
        assert!(note_events(&automatic.score, NoteId(0)).len() > 1);
        assert!(
            note_events(&automatic.score, NoteId(0))
                .iter()
                .any(|e| e.duration.tuplet.is_some())
        );
        let options: Options =
            serde_json::from_str(r#"{"durations":{"0":{"value":"half","dots":0}}}"#).unwrap();
        let corrected = transcribe(&input, &settings, &options, "test").unwrap();
        let events = note_events(&corrected.score, NoteId(0));
        assert_eq!(events.len(), 1);
        assert_eq!(events[0].duration, Duration::new(2));
        let EventKind::Chord(notes) = &events[0].kind else {
            panic!("expected note")
        };
        assert!(!notes[0].tie_from && !notes[0].tie_to);
        assert_eq!(notes[0].pitch.class, PitchClass::B);
        assert_eq!(notes[0].pitch.accidental, -1);
        assert_eq!(corrected.timing[0].start, automatic.timing[0].start);
        assert_eq!(corrected.timing[0].end, 1920);
        assert_eq!(corrected.timing[1].start, automatic.timing[1].start);
        assert_eq!(corrected.timing[1].end, automatic.timing[1].end);
        assert_eq!(corrected.timing.len(), input.notes.len());
    }
    #[test]
    fn corrected_durations_preserve_overlaps_and_split_only_at_musical_boundaries() {
        let input = midi(&[(60, 2880, 4640, 0), (64, 3840, 4800, 0)]);
        let options: Options =
            serde_json::from_str(r#"{"durations":{"0":{"value":"half"}}}"#).unwrap();
        let corrected = transcribe(&input, &Settings::default(), &options, "test").unwrap();
        assert_eq!(corrected.timing[0].start, 2880);
        assert_eq!(corrected.timing[0].end, 4800);
        assert_ne!(corrected.timing[0].voice, corrected.timing[1].voice);
        assert_eq!(corrected.timing.len(), 2);
        let events = note_events(&corrected.score, NoteId(0));
        assert_eq!(events.len(), 2);
        assert!(events.iter().all(|e| e.duration == Duration::new(4)));
        assert_eq!(
            events
                .iter()
                .map(|e| e.duration.ticks().unwrap())
                .sum::<u32>(),
            1920
        );
    }
    #[test]
    fn shorter_duration_creates_a_rest_without_moving_or_removing_the_next_note() {
        let input = midi(&[(60, 0, 1920, 0), (64, 1920, 2880, 0)]);
        let options: Options =
            serde_json::from_str(r#"{"durations":{"0":{"value":"quarter"}}}"#).unwrap();
        let corrected = transcribe(&input, &Settings::default(), &options, "test").unwrap();
        assert_eq!(corrected.timing.len(), 2);
        assert_eq!(corrected.timing[0].end, 960);
        assert_eq!(corrected.timing[1].start, 1920);
        assert!(
            corrected
                .score
                .warnings
                .iter()
                .any(|w| w.code == "shortened-duration" && w.notes == vec![NoteId(0)])
        );
        assert!(
            corrected.score.parts[0].staves[0].measures[0].voices[0]
                .events
                .iter()
                .any(|e| {
                    e.offset == 960
                        && e.duration == Duration::new(4)
                        && matches!(e.kind, EventKind::Rest)
                })
        );
    }
    #[test]
    fn duration_corrections_are_strict_and_legacy_assignments_still_load() {
        let legacy: Options =
            serde_json::from_str(r#"{"tracks":[],"assignments":{"0":{"hand":"left","voice":2}}}"#)
                .unwrap();
        assert!(legacy.durations.is_empty());
        let mut options = legacy;
        options.durations.insert(
            NoteId(0),
            NoteDuration {
                value: NoteValue::Half,
                dots: 1,
            },
        );
        let saved = serde_json::to_string(&options).unwrap();
        let restored: Options = serde_json::from_str(&saved).unwrap();
        assert_eq!(
            restored.durations[&NoteId(0)],
            options.durations[&NoteId(0)]
        );
        assert_eq!(restored.assignments[&NoteId(0)].hand, Some(Hand::Left));
        assert_eq!(restored.assignments[&NoteId(0)].voice, Some(VoiceId(2)));
        let input = midi(&[(60, 0, 1760, 0)]);
        let result = transcribe(&input, &Settings::default(), &restored, "test").unwrap();
        assert_eq!(result.timing[0].end, 2880);
        assert_eq!(result.timing[0].hand, Some(Hand::Left));
        assert_eq!(result.timing[0].voice, VoiceId(2));
        options.durations.get_mut(&NoteId(0)).unwrap().dots = 3;
        assert!(
            transcribe(&input, &Settings::default(), &options, "test")
                .unwrap_err()
                .to_string()
                .contains("dots")
        );
        options.durations.clear();
        options.durations.insert(
            NoteId(99),
            NoteDuration {
                value: NoteValue::Half,
                dots: 0,
            },
        );
        assert!(
            transcribe(&input, &Settings::default(), &options, "test")
                .unwrap_err()
                .to_string()
                .contains("unknown note 99")
        );
        assert!(
            serde_json::from_str::<Options>(r#"{"durations":{"0":{"value":"banana"}}}"#).is_err()
        );
        assert!(
            serde_json::from_str::<Options>(r#"{"durations":{"0":{"value":"half","tuplet":3}}}"#)
                .is_err()
        );
    }
    #[test]
    fn pathological_long_chords_hit_the_expansion_budget() {
        let notes: Vec<_> = (0..1000)
            .map(|i| (21 + (i % 88) as u8, 0, 960 * 1024, 0))
            .collect();
        let input = midi(&notes);
        let error = transcribe(
            &input,
            &Settings::default(),
            &Options::default(),
            "large chord",
        )
        .unwrap_err();
        assert!(error.to_string().contains("200,000"));
    }
}
