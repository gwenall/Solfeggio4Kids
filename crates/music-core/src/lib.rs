//! Backend-independent, spelled musical notation. Time is measured in 960 ticks per quarter.
use serde::{Deserialize, Serialize};
use std::fmt;
use thiserror::Error;

pub const TICKS_PER_QUARTER: u32 = 960;

#[derive(Debug, Error)]
#[error("{0}")]
pub struct MusicError(pub String);

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum PitchClass {
    C,
    D,
    E,
    F,
    G,
    A,
    B,
}
impl PitchClass {
    pub const ALL: [Self; 7] = [
        Self::C,
        Self::D,
        Self::E,
        Self::F,
        Self::G,
        Self::A,
        Self::B,
    ];
    pub fn semitone(self) -> u8 {
        [0, 2, 4, 5, 7, 9, 11][self.index()]
    }
    pub fn index(self) -> usize {
        Self::ALL.iter().position(|x| *x == self).unwrap_or(0)
    }
    pub fn name(self, solfege: bool) -> &'static str {
        if solfege {
            ["Do", "Ré", "Mi", "Fa", "Sol", "La", "Si"][self.index()]
        } else {
            ["C", "D", "E", "F", "G", "A", "B"][self.index()]
        }
    }
    pub fn alias(s: &str) -> Result<Self, MusicError> {
        match s.to_lowercase().as_str() {
            "c" | "do" => Ok(Self::C),
            "d" | "re" | "ré" => Ok(Self::D),
            "e" | "mi" => Ok(Self::E),
            "f" | "fa" => Ok(Self::F),
            "g" | "sol" => Ok(Self::G),
            "a" | "la" => Ok(Self::A),
            "b" | "si" => Ok(Self::B),
            _ => Err(MusicError(format!("Unknown note name: {s}"))),
        }
    }
}
impl fmt::Display for PitchClass {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.name(false))
    }
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Pitch {
    pub class: PitchClass,
    pub accidental: i8,
    pub octave: i8,
}
impl Pitch {
    pub fn from_midi(midi: u8, prefer_flats: bool) -> Self {
        use PitchClass::*;
        let sharp = [
            (C, 0),
            (C, 1),
            (D, 0),
            (D, 1),
            (E, 0),
            (F, 0),
            (F, 1),
            (G, 0),
            (G, 1),
            (A, 0),
            (A, 1),
            (B, 0),
        ];
        let flat = [
            (C, 0),
            (D, -1),
            (D, 0),
            (E, -1),
            (E, 0),
            (F, 0),
            (G, -1),
            (G, 0),
            (A, -1),
            (A, 0),
            (B, -1),
            (B, 0),
        ];
        let (class, accidental) = if prefer_flats { flat } else { sharp }[(midi % 12) as usize];
        Self {
            class,
            accidental,
            octave: (midi / 12) as i8 - 1,
        }
    }
    /// Prefer the diatonic spelling implied by the recorded key, including E♯/B♯
    /// and C♭/F♭ where appropriate. MIDI still cannot resolve all enharmonic intent.
    pub fn in_key(midi: u8, key: KeySignature) -> Self {
        let mut expected = [0i8; 7];
        let order = if key.fifths >= 0 {
            [
                PitchClass::F,
                PitchClass::C,
                PitchClass::G,
                PitchClass::D,
                PitchClass::A,
                PitchClass::E,
                PitchClass::B,
            ]
        } else {
            [
                PitchClass::B,
                PitchClass::E,
                PitchClass::A,
                PitchClass::D,
                PitchClass::G,
                PitchClass::C,
                PitchClass::F,
            ]
        };
        for class in order
            .into_iter()
            .take(key.fifths.unsigned_abs().min(7) as usize)
        {
            expected[class.index()] = key.fifths.signum();
        }
        let default = Self::from_midi(midi, key.fifths < 0);
        let mut best = (i32::MAX, default);
        for octave in -1..=9 {
            for class in PitchClass::ALL {
                for accidental in -2i8..=2 {
                    let pitch = Self {
                        class,
                        accidental,
                        octave,
                    };
                    if pitch.midi().ok() != Some(midi) {
                        continue;
                    }
                    let cost = i32::from((accidental - expected[class.index()]).abs()) * 10
                        + i32::from(accidental.abs()) * 2
                        + if (key.fifths < 0 && accidental > 0)
                            || (key.fifths >= 0 && accidental < 0)
                        {
                            1
                        } else {
                            0
                        };
                    if cost < best.0 {
                        best = (cost, pitch);
                    }
                }
            }
        }
        best.1
    }
    pub fn midi(self) -> Result<u8, MusicError> {
        let n = (i16::from(self.octave) + 1) * 12
            + i16::from(self.class.semitone())
            + i16::from(self.accidental);
        if !(0..=127).contains(&n) || !(-2..=2).contains(&self.accidental) {
            return Err(MusicError(
                "Pitch is outside MIDI range or has an invalid accidental".into(),
            ));
        }
        Ok(n as u8)
    }
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct NoteId(pub u32);
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub struct VoiceId(pub u8);
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct SourceRef {
    pub track: u16,
    pub event: u32,
    pub channel: u8,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Hand {
    Left,
    Right,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Clef {
    Treble,
    Bass,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Origin {
    Extracted,
    Inferred,
    User,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Warning {
    pub code: String,
    pub message: String,
    pub notes: Vec<NoteId>,
}
impl Warning {
    pub fn new(code: &str, message: impl Into<String>) -> Self {
        Self {
            code: code.into(),
            message: message.into(),
            notes: vec![],
        }
    }
    pub fn for_notes(mut self, notes: Vec<NoteId>) -> Self {
        self.notes = notes;
        self
    }
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Tuplet {
    pub actual: u8,
    pub normal: u8,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Duration {
    pub denominator: u8,
    pub dots: u8,
    pub tuplet: Option<Tuplet>,
}
impl Duration {
    pub fn new(denominator: u8) -> Self {
        Self {
            denominator,
            dots: 0,
            tuplet: None,
        }
    }
    pub fn ticks(self) -> Result<u32, MusicError> {
        if ![1, 2, 4, 8, 16, 32, 64].contains(&self.denominator) || self.dots > 2 {
            return Err(MusicError(
                "Duration must be a whole to 64th note with at most two dots".into(),
            ));
        }
        let mut ticks = TICKS_PER_QUARTER * 4 / u32::from(self.denominator);
        let base = ticks;
        for dot in 1..=self.dots {
            ticks += base >> dot;
        }
        if let Some(t) = self.tuplet {
            if t.actual < 2
                || t.actual > 9
                || t.normal == 0
                || t.normal > 8
                || !(ticks * u32::from(t.normal)).is_multiple_of(u32::from(t.actual))
            {
                return Err(MusicError("Unsupported or inexact tuplet ratio".into()));
            }
            ticks = ticks * u32::from(t.normal) / u32::from(t.actual);
        }
        Ok(ticks)
    }
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Beam {
    Begin,
    Continue,
    End,
    None,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Note {
    pub id: NoteId,
    pub pitch: Pitch,
    pub velocity: u8,
    pub source: Option<SourceRef>,
    pub tie_from: bool,
    pub tie_to: bool,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum EventKind {
    Chord(Vec<Note>),
    Rest,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Event {
    pub offset: u32,
    pub duration: Duration,
    pub kind: EventKind,
    pub beam: Beam,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Voice {
    pub id: VoiceId,
    pub events: Vec<Event>,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct TimeSignature {
    pub numerator: u8,
    pub denominator: u8,
}
impl Default for TimeSignature {
    fn default() -> Self {
        Self {
            numerator: 4,
            denominator: 4,
        }
    }
}
impl TimeSignature {
    pub fn ticks(self) -> Result<u32, MusicError> {
        if self.numerator == 0
            || self.numerator > 32
            || ![1, 2, 4, 8, 16, 32].contains(&self.denominator)
        {
            return Err(MusicError(
                "Time signature needs 1–32 beats and a power-of-two denominator".into(),
            ));
        }
        Ok(u32::from(self.numerator) * TICKS_PER_QUARTER * 4 / u32::from(self.denominator))
    }
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct KeySignature {
    pub fifths: i8,
    pub minor: bool,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Change<T> {
    pub tick: u32,
    pub value: T,
    pub origin: Origin,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Measure {
    pub number: u32,
    pub start: u32,
    pub length: u32,
    pub time: TimeSignature,
    pub key: KeySignature,
    pub voices: Vec<Voice>,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Staff {
    pub id: u8,
    pub clef: Clef,
    pub hand: Option<Hand>,
    pub measures: Vec<Measure>,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Part {
    pub name: String,
    pub staves: Vec<Staff>,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Score {
    pub title: String,
    pub parts: Vec<Part>,
    pub tempos: Vec<Change<u32>>,
    pub warnings: Vec<Warning>,
    pub assignment_origin: Origin,
}
impl Score {
    /// Check renderer preconditions and ensure every voice fills its measure exactly.
    pub fn validate(&self) -> Result<(), MusicError> {
        if self.parts.is_empty() {
            return Err(MusicError("Score has no parts".into()));
        }
        for part in &self.parts {
            if part.staves.is_empty() {
                return Err(MusicError("Part has no staves".into()));
            }
            for staff in &part.staves {
                for measure in &staff.measures {
                    measure.time.ticks()?;
                    if !(-7..=7).contains(&measure.key.fifths) {
                        return Err(MusicError("Key signature must have −7 to 7 fifths".into()));
                    }
                    for voice in &measure.voices {
                        let mut cursor = 0;
                        for event in &voice.events {
                            if event.offset != cursor {
                                return Err(MusicError(format!(
                                    "Measure {} voice {} has a gap or overlap",
                                    measure.number, voice.id.0
                                )));
                            }
                            cursor += event.duration.ticks()?;
                            if let EventKind::Chord(notes) = &event.kind {
                                if notes.is_empty() {
                                    return Err(MusicError("Empty chord".into()));
                                }
                                for note in notes {
                                    note.pitch.midi()?;
                                }
                            }
                        }
                        if cursor != measure.length {
                            return Err(MusicError(format!(
                                "Measure {} voice {} has duration {cursor}, expected {}",
                                measure.number, voice.id.0, measure.length
                            )));
                        }
                    }
                }
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn scientific_pitch_and_roundtrip() {
        assert_eq!(
            Pitch::from_midi(60, false),
            Pitch {
                class: PitchClass::C,
                accidental: 0,
                octave: 4
            }
        );
        for n in 0..=127 {
            for flats in [false, true] {
                assert_eq!(Pitch::from_midi(n, flats).midi().unwrap(), n);
            }
        }
        assert_eq!(Pitch::from_midi(21, false).octave, 0);
        assert_eq!(Pitch::from_midi(108, false).octave, 8);
    }
    #[test]
    fn spelling_follows_sharp_and_flat_keys() {
        assert_eq!(
            Pitch::in_key(
                65,
                KeySignature {
                    fifths: 6,
                    minor: false
                }
            )
            .class,
            PitchClass::E
        );
        let cb = Pitch::in_key(
            59,
            KeySignature {
                fifths: -7,
                minor: false,
            },
        );
        assert_eq!(cb.class, PitchClass::C);
        assert_eq!(cb.octave, 4);
        assert_eq!(cb.accidental, -1);
    }
    #[test]
    fn aliases_and_durations() {
        assert_eq!(
            PitchClass::alias("Ré").unwrap(),
            PitchClass::alias("Re").unwrap()
        );
        assert_eq!(
            Duration {
                denominator: 8,
                dots: 1,
                tuplet: None
            }
            .ticks()
            .unwrap(),
            720
        );
        assert_eq!(
            Duration {
                denominator: 8,
                dots: 0,
                tuplet: Some(Tuplet {
                    actual: 3,
                    normal: 2
                })
            }
            .ticks()
            .unwrap(),
            320
        );
        assert!(Duration::new(0).ticks().is_err());
    }
}
