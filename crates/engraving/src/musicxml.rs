//! MusicXML 4.0 partwise export. Custom geometries remain named metadata; standard
//! readers get the nearest standard notehead, with exact pitch, rhythm and colour.
use crate::EngravingError;
use configuration::{Naming, Settings};
use music_core::*;
use std::fmt::Write;
fn xml(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&apos;")
}
fn note_type(d: u8) -> &'static str {
    match d {
        1 => "whole",
        2 => "half",
        4 => "quarter",
        8 => "eighth",
        16 => "16th",
        32 => "32nd",
        _ => "64th",
    }
}
fn notehead(shape: &str) -> &'static str {
    match shape {
        "circle" => "normal",
        "square" => "square",
        "triangle_up" => "triangle",
        "triangle_down" => "inverted triangle",
        "oval" => "normal",
        _ => "other",
    }
}
pub fn export(score: &Score, settings: &Settings) -> Result<String, EngravingError> {
    score
        .validate()
        .map_err(|e| EngravingError::Invalid(e.to_string()))?;
    settings
        .validate()
        .map_err(|e| EngravingError::Invalid(e.to_string()))?;
    let mut out = format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<score-partwise version=\"4.0\"><work><work-title>{}</work-title></work><identification><encoding><software>Solfeggio4Kids</software></encoding><miscellaneous><miscellaneous-field name=\"solfeggio4kids-profile\">{}</miscellaneous-field>",
        xml(&score.title),
        xml(&settings.profile)
    );
    for (octave, shape) in &settings.octaves.shapes {
        let _ = write!(
            out,
            "<miscellaneous-field name=\"solfeggio4kids-octave-{octave}\">{}</miscellaneous-field>",
            xml(&shape.0)
        );
    }
    out += "</miscellaneous></identification>";
    let (w, h) = settings.layout.dimensions_mm();
    let m = settings.layout.margin_mm;
    // Standard MusicXML scale: 40 tenths = 7 mm.
    let _ = write!(
        out,
        "<defaults><scaling><millimeters>7</millimeters><tenths>40</tenths></scaling><page-layout><page-height>{}</page-height><page-width>{}</page-width><page-margins type=\"both\"><left-margin>{}</left-margin><right-margin>{}</right-margin><top-margin>{}</top-margin><bottom-margin>{}</bottom-margin></page-margins></page-layout></defaults><part-list>",
        h * 40.0 / 7.0,
        w * 40.0 / 7.0,
        m * 40.0 / 7.0,
        m * 40.0 / 7.0,
        m * 40.0 / 7.0,
        m * 40.0 / 7.0
    );
    for (i, part) in score.parts.iter().enumerate() {
        let _ = write!(
            out,
            "<score-part id=\"P{}\"><part-name>{}</part-name></score-part>",
            i + 1,
            xml(&part.name)
        );
    }
    out += "</part-list>";
    for (i, part) in score.parts.iter().enumerate() {
        let _ = write!(out, "<part id=\"P{}\">", i + 1);
        let primary = part
            .staves
            .first()
            .ok_or_else(|| EngravingError::Invalid("Part has no staves".into()))?;
        let mut previous_time = None;
        let mut previous_key = None;
        for (mi, measure) in primary.measures.iter().enumerate() {
            let _ = write!(
                out,
                "<measure number=\"{}\" implicit=\"{}\">",
                measure.number,
                if measure.length != measure.time.ticks().unwrap_or(measure.length) {
                    "yes"
                } else {
                    "no"
                }
            );
            out += "<attributes>";
            if mi == 0 {
                let _ = write!(out, "<divisions>{TICKS_PER_QUARTER}</divisions>");
            }
            if previous_key != Some(measure.key) {
                let _ = write!(
                    out,
                    "<key><fifths>{}</fifths><mode>{}</mode></key>",
                    measure.key.fifths,
                    if measure.key.minor { "minor" } else { "major" }
                );
                previous_key = Some(measure.key);
            }
            if previous_time != Some(measure.time) {
                let _ = write!(
                    out,
                    "<time><beats>{}</beats><beat-type>{}</beat-type></time>",
                    measure.time.numerator, measure.time.denominator
                );
                previous_time = Some(measure.time);
            }
            if mi == 0 {
                let _ = write!(out, "<staves>{}</staves>", part.staves.len());
                for (si, staff) in part.staves.iter().enumerate() {
                    let _ = write!(
                        out,
                        "<clef number=\"{}\"><sign>{}</sign><line>{}</line></clef>",
                        si + 1,
                        if staff.clef == Clef::Treble { "G" } else { "F" },
                        if staff.clef == Clef::Treble { 2 } else { 4 }
                    );
                }
            }
            out += "</attributes>";
            for tempo in score
                .tempos
                .iter()
                .filter(|t| t.tick >= measure.start && t.tick < measure.start + measure.length)
            {
                let bpm = 60_000_000.0 / f64::from(tempo.value.max(1));
                let _ = write!(
                    out,
                    "<direction placement=\"above\"><direction-type><metronome><beat-unit>quarter</beat-unit><per-minute>{bpm:.3}</per-minute></metronome></direction-type><offset>{}</offset><sound tempo=\"{bpm:.3}\"/></direction>",
                    tempo.tick - measure.start
                );
            }
            let mut first_voice = true;
            for (si, staff) in part.staves.iter().enumerate() {
                let sm = staff.measures.get(mi).ok_or_else(|| {
                    EngravingError::Invalid("Staves have different measure counts".into())
                })?;
                for voice in &sm.voices {
                    if !first_voice {
                        let _ = write!(
                            out,
                            "<backup><duration>{}</duration></backup>",
                            measure.length
                        );
                    }
                    first_voice = false;
                    let voice_id = si * 32 + voice.id.0 as usize;
                    for (ei, event) in voice.events.iter().enumerate() {
                        let ticks = event
                            .duration
                            .ticks()
                            .map_err(|e| EngravingError::Invalid(e.to_string()))?;
                        let notes: Vec<Option<&Note>> = match &event.kind {
                            EventKind::Rest => vec![None],
                            EventKind::Chord(ns) => ns.iter().map(Some).collect(),
                        };
                        for (ni, note) in notes.into_iter().enumerate() {
                            if let Some(n) = note {
                                let _ = write!(
                                    out,
                                    "<note color=\"{}\" id=\"n-{}-{}-{}-{}-{}\">",
                                    settings.notes.color(n.pitch),
                                    i,
                                    si,
                                    mi,
                                    ei,
                                    n.id.0
                                );
                            } else {
                                out += "<note>";
                            }
                            if ni > 0 {
                                out += "<chord/>";
                            }
                            if let Some(n) = note {
                                let _ = write!(
                                    out,
                                    "<pitch><step>{}</step><alter>{}</alter><octave>{}</octave></pitch>",
                                    n.pitch.class, n.pitch.accidental, n.pitch.octave
                                );
                            } else {
                                out += "<rest/>";
                            }
                            let _ = write!(out, "<duration>{ticks}</duration>");
                            if let Some(n) = note {
                                if n.tie_from {
                                    out += "<tie type=\"stop\"/>";
                                }
                                if n.tie_to {
                                    out += "<tie type=\"start\"/>";
                                }
                            }
                            let _ = write!(
                                out,
                                "<voice>{voice_id}</voice><type>{}</type>",
                                note_type(event.duration.denominator)
                            );
                            for _ in 0..event.duration.dots {
                                out += "<dot/>";
                            }
                            if let Some(t) = event.duration.tuplet {
                                let _ = write!(
                                    out,
                                    "<time-modification><actual-notes>{}</actual-notes><normal-notes>{}</normal-notes></time-modification>",
                                    t.actual, t.normal
                                );
                            }
                            if let Some(n) = note {
                                let shape = settings.shape(n.pitch.octave);
                                let _ = write!(
                                    out,
                                    "<notehead filled=\"{}\" color=\"{}\">{}</notehead>",
                                    if event.duration.denominator <= 2 {
                                        "no"
                                    } else {
                                        "yes"
                                    },
                                    settings.notes.color(n.pitch),
                                    notehead(&shape.id.0)
                                );
                            }
                            let _ = write!(out, "<staff>{}</staff>", si + 1);
                            if note.is_some() && ni == 0 {
                                let levels = event.duration.denominator.ilog2().saturating_sub(2);
                                for level in 1..=levels {
                                    let threshold = 4u8 << level;
                                    let joins = |other: Option<&Event>| {
                                        other.is_some_and(|e| {
                                            matches!(e.kind, EventKind::Chord(_))
                                                && e.duration.denominator >= threshold
                                                && e.duration.tuplet == event.duration.tuplet
                                        })
                                    };
                                    let prev = matches!(event.beam, Beam::Continue | Beam::End)
                                        && joins(
                                            ei.checked_sub(1).and_then(|j| voice.events.get(j)),
                                        );
                                    let next = matches!(event.beam, Beam::Begin | Beam::Continue)
                                        && joins(voice.events.get(ei + 1));
                                    let value = match (prev, next) {
                                        (false, true) => Some("begin"),
                                        (true, true) => Some("continue"),
                                        (true, false) => Some("end"),
                                        _ => None,
                                    };
                                    if let Some(value) = value {
                                        let _ =
                                            write!(out, "<beam number=\"{level}\">{value}</beam>");
                                    }
                                }
                            }
                            if let Some(n) = note {
                                out += "<notations>";
                                if n.tie_from {
                                    out += "<tied type=\"stop\"/>";
                                }
                                if n.tie_to {
                                    out += "<tied type=\"start\"/>";
                                }
                                let shape = settings.shape(n.pitch.octave);
                                let _ = write!(
                                    out,
                                    "<other-notation type=\"single\">Solfeggio4Kids shape: {}</other-notation></notations>",
                                    xml(&shape.id.0)
                                );
                                if settings.notation.show_note_labels && ni == 0 {
                                    let _ = write!(
                                        out,
                                        "<lyric><text>{}</text></lyric>",
                                        xml(n
                                            .pitch
                                            .class
                                            .name(settings.notation.naming == Naming::Solfege))
                                    );
                                }
                            }
                            out += "</note>";
                        }
                    }
                }
            }
            if mi + 1 == primary.measures.len() {
                out += "<barline location=\"right\"><bar-style>light-heavy</bar-style></barline>";
            }
            out += "</measure>";
        }
        out += "</part>";
    }
    out += "</score-partwise>\n";
    Ok(out)
}
