use music_core::*;
use musicxml_import::parse;

fn wrap(body: &str) -> String {
    format!(
        r#"<?xml version="1.0"?><!DOCTYPE score-partwise PUBLIC "-//Recordare//DTD MusicXML 4.0 Partwise//EN" "http://www.musicxml.org/dtds/partwise.dtd"><score-partwise version="4.0"><work><work-title>Written flats</work-title></work><part-list><score-part id="P1"><part-name>Piano</part-name></score-part></part-list><part id="P1">{body}</part></score-partwise>"#
    )
}
fn note(step: &str, alter: i8, octave: i8, duration: u32, kind: &str, extra: &str) -> String {
    format!(
        "<note><pitch><step>{step}</step><alter>{alter}</alter><octave>{octave}</octave></pitch><duration>{duration}</duration><voice>1</voice><type>{kind}</type>{extra}</note>"
    )
}
fn pitches(score: &Score) -> Vec<Pitch> {
    score
        .parts
        .iter()
        .flat_map(|p| &p.staves)
        .flat_map(|s| &s.measures)
        .flat_map(|m| &m.voices)
        .flat_map(|v| &v.events)
        .flat_map(|e| match &e.kind {
            EventKind::Chord(ns) => ns.iter().map(|n| n.pitch).collect(),
            EventKind::Rest => vec![],
        })
        .collect()
}
#[test]
fn keeps_written_flats_naturals_and_key_without_enharmonic_inference() {
    let xml = wrap(&format!(
        "<measure number=\"1\"><attributes><divisions>480</divisions><key><fifths>-1</fifths><mode>minor</mode></key><time><beats>4</beats><beat-type>4</beat-type></time><clef><sign>G</sign><line>2</line></clef></attributes>{}{}{}{}{}</measure>",
        note("B", -1, 4, 480, "quarter", ""),
        note("E", -1, 4, 480, "quarter", ""),
        note("F", 0, 4, 480, "quarter", ""),
        note("F", 1, 4, 240, "eighth", "<beam number=\"1\">begin</beam>"),
        note("B", 0, 4, 240, "eighth", "<beam number=\"1\">end</beam>")
    ));
    let score = parse(&xml).unwrap();
    assert_eq!(score.title, "Written flats");
    assert_eq!(score.parts[0].staves[0].measures[0].key.fifths, -1);
    let actual: Vec<_> = pitches(&score)
        .iter()
        .map(|p| (p.class, p.accidental, p.octave))
        .collect();
    assert_eq!(
        actual,
        vec![
            (PitchClass::B, -1, 4),
            (PitchClass::E, -1, 4),
            (PitchClass::F, 0, 4),
            (PitchClass::F, 1, 4),
            (PitchClass::B, 0, 4)
        ]
    );
}
#[test]
fn grand_staff_chords_backups_voices_and_ties_preserve_durations() {
    let xml = wrap(
        r#"<measure number="1"><attributes><divisions>1</divisions><staves>2</staves><clef number="1"><sign>G</sign><line>2</line></clef><clef number="2"><sign>F</sign><line>4</line></clef></attributes>
    <note><pitch><step>C</step><octave>4</octave></pitch><duration>4</duration><tie type="start"/><voice>1</voice><type>whole</type><staff>1</staff></note>
    <note><chord/><pitch><step>C</step><octave>5</octave></pitch><duration>4</duration><voice>1</voice><type>whole</type><staff>1</staff></note>
    <backup><duration>4</duration></backup><note><pitch><step>E</step><octave>3</octave></pitch><duration>4</duration><voice>2</voice><type>whole</type><staff>2</staff></note></measure>
    <measure number="2"><note><pitch><step>C</step><octave>4</octave></pitch><duration>4</duration><tie type="stop"/><voice>1</voice><type>whole</type><staff>1</staff></note></measure>"#,
    );
    let score = parse(&xml).unwrap();
    assert_eq!(score.parts[0].staves.len(), 2);
    assert_eq!(score.parts[0].staves[1].clef, Clef::Bass);
    let first = &score.parts[0].staves[0].measures[0].voices[0].events[0];
    match &first.kind {
        EventKind::Chord(ns) => {
            assert_eq!(ns.len(), 2);
            assert!(ns[0].tie_to);
        }
        _ => panic!("Expected chord"),
    }
    assert_eq!(
        score.parts[0].staves[1].measures[1].voices[0].events[0]
            .duration
            .ticks()
            .unwrap(),
        3840
    );
    score.validate().unwrap();
}
#[test]
fn pickup_and_tuplets_keep_exact_ticks() {
    let xml = wrap(&format!(
        "<measure number=\"0\" implicit=\"yes\"><attributes><divisions>3</divisions></attributes>{}</measure><measure number=\"1\">{}<forward><duration>11</duration></forward></measure>",
        note("C", 0, 4, 3, "quarter", ""),
        note(
            "D",
            0,
            4,
            1,
            "eighth",
            "<time-modification><actual-notes>3</actual-notes><normal-notes>2</normal-notes></time-modification>"
        )
    ));
    // A remaining non-dyadic implicit gap must be explicit, never guessed.
    assert!(parse(&xml).unwrap_err().to_string().contains("tuplet rest"));
    let xml = wrap(&format!(
        "<measure number=\"0\" implicit=\"yes\"><attributes><divisions>3</divisions></attributes>{}</measure><measure number=\"1\" implicit=\"yes\">{}{}{}</measure>",
        note("C", 0, 4, 3, "quarter", ""),
        note(
            "D",
            0,
            4,
            1,
            "eighth",
            "<time-modification><actual-notes>3</actual-notes><normal-notes>2</normal-notes></time-modification>"
        ),
        note(
            "E",
            0,
            4,
            1,
            "eighth",
            "<time-modification><actual-notes>3</actual-notes><normal-notes>2</normal-notes></time-modification>"
        ),
        note(
            "F",
            0,
            4,
            1,
            "eighth",
            "<time-modification><actual-notes>3</actual-notes><normal-notes>2</normal-notes></time-modification>"
        )
    ));
    let score = parse(&xml).unwrap();
    assert_eq!(score.parts[0].staves[0].measures[0].length, 960);
    assert_eq!(
        score.parts[0].staves[0].measures[1].voices[0].events[0]
            .duration
            .ticks()
            .unwrap(),
        320
    );
}
#[test]
fn rejects_malformed_unsafe_and_unsupported_music_instead_of_silent_loss() {
    for tag in ["grace", "repeat", "transpose", "unpitched", "tremolo"] {
        assert!(
            parse(&wrap(&format!("<measure number=\"1\"><{tag}/></measure>"))).is_err(),
            "{tag}"
        );
    }
    assert!(parse("<!DOCTYPE score-partwise [<!ENTITY leak SYSTEM 'file:///etc/passwd'>]><score-partwise/>").unwrap_err().to_string().contains("entity"));
    assert!(parse("<score-partwise><part>").is_err());
}
#[test]
fn decorations_produce_actionable_warnings() {
    let score = parse(&wrap(&format!(
        "<measure number=\"1\">{}</measure>",
        note(
            "C",
            0,
            4,
            4,
            "whole",
            "<notations><slur type=\"start\"/></notations><lyric><text>Do</text></lyric>"
        )
    )))
    .unwrap();
    assert_eq!(score.warnings.len(), 2);
    assert!(score.warnings.iter().any(|w| w.message.contains("Lyrics")));
}

#[test]
fn preserves_direct_tempo_and_notated_tie_and_rejects_navigation() {
    let score = parse(&wrap(&format!(
        "<measure number=\"1\"><sound tempo=\"120\"/>{}</measure>",
        note(
            "B",
            -1,
            4,
            4,
            "whole",
            "<notations><tied type=\"start\"/></notations>"
        )
    )))
    .unwrap();
    assert_eq!(score.tempos[0].value, 500_000);
    match &score.parts[0].staves[0].measures[0].voices[0].events[0].kind {
        EventKind::Chord(notes) => assert!(notes[0].tie_to),
        _ => panic!("Expected note"),
    }
    assert!(
        parse(&wrap(
            "<measure number=\"1\"><sound dacapo=\"yes\"/></measure>"
        ))
        .unwrap_err()
        .to_string()
        .contains("navigation")
    );
    assert!(parse(&wrap("<measure number=\"1\"><direction><offset>9223372036854775807</offset><sound tempo=\"120\"/></direction></measure>")).unwrap_err().to_string().contains("overflow"));
}

#[test]
fn rejects_multiple_or_numbered_keys_and_meters() {
    for value in [
        "<key><fifths>-1</fifths></key><key><fifths>1</fifths></key>",
        "<key number=\"2\"><fifths>-1</fifths></key>",
        "<time number=\"2\"><beats>4</beats><beat-type>4</beat-type></time>",
        "<time><beats>3</beats><beat-type>8</beat-type><beats>2</beats><beat-type>4</beat-type></time>",
    ] {
        assert!(
            parse(&wrap(&format!(
                "<measure number=\"1\"><attributes>{value}</attributes></measure>"
            )))
            .is_err(),
            "{value}"
        );
    }
}

#[test]
fn rejects_unaligned_parts() {
    let first = wrap(&format!(
        "<measure number=\"0\" implicit=\"yes\">{}</measure>",
        note("C", 0, 4, 1, "quarter", "")
    ));
    let xml = first.replace(
        "</score-partwise>",
        &format!(
            "<part id=\"P2\"><measure number=\"1\">{}</measure></part></score-partwise>",
            note("C", 0, 3, 4, "whole", "")
        ),
    );
    assert!(parse(&xml).unwrap_err().to_string().contains("aligned"));
}
