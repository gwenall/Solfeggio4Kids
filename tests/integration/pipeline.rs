use configuration::{Naming, Paper, Preset, ScoreMode, Settings};
use engraving::{Engraver, lilypond::LilyPond, musicxml};
use music_core::*;
use std::{
    collections::{BTreeMap, BTreeSet},
    path::PathBuf,
};
use transcription::{Assignment, Options};
fn fixture(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../tests/fixtures")
        .join(format!("{name}.mid"))
}
fn convert(name: &str, settings: &Settings) -> transcription::TranscriptionResult {
    let input = midi_import::load(&fixture(name)).unwrap();
    transcription::transcribe(&input, settings, &Options::default(), name).unwrap()
}
#[test]
fn duration_correction_reaches_exports_and_is_rejected_for_musicxml_input() {
    let settings = Settings::default();
    let input = midi_import::load(&fixture("baa-baa-black-sheep")).unwrap();
    let options: Options =
        serde_json::from_str(r#"{"durations":{"0":{"value":"half","dots":0}}}"#).unwrap();
    let result = transcription::transcribe(&input, &settings, &options, "duration edit").unwrap();
    assert_eq!(identities(&result.score)[&NoteId(0)].1, 1920);
    assert_eq!(identities(&result.score).len(), input.notes.len());
    let xml = musicxml::export(&result.score, &settings).unwrap();
    let imported = musicxml_import::parse(&xml).unwrap();
    let imported_lengths: Vec<_> = identities(&imported)
        .values()
        .map(|value| value.1)
        .collect();
    assert!(imported_lengths.contains(&1920));
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("score.musicxml");
    std::fs::write(&path, xml).unwrap();
    assert!(
        engraving::import_score(&path, &settings, &options)
            .unwrap_err()
            .contains("duration/hand/voice corrections apply to MIDI")
    );
}
fn identities(score: &Score) -> BTreeMap<NoteId, (u8, u32)> {
    let mut result = BTreeMap::new();
    for part in &score.parts {
        for staff in &part.staves {
            for measure in &staff.measures {
                for voice in &measure.voices {
                    for event in &voice.events {
                        if let EventKind::Chord(notes) = &event.kind {
                            for note in notes {
                                let value = result
                                    .entry(note.id)
                                    .or_insert((note.pitch.midi().unwrap(), 0));
                                value.1 += event.duration.ticks().unwrap();
                            }
                        }
                    }
                }
            }
        }
    }
    result
}
#[test]
fn every_fixture_preserves_source_notes_and_exact_quantized_lengths() {
    for name in [
        "baa-baa-black-sheep",
        "baa-baa-black-sheep-reference",
        "une-jeune-fillette",
        "une-jeune-fillette-reprises",
        "une-jeune-fillette-main-droite",
        "notehead-readability",
        "two-hand-piano",
        "polyphonic",
        "cross-hands",
        "dotted-tuplets",
        "ties-rests",
        "signature-tempo-changes",
        "ambiguous-key",
        "merged-hands",
        "dense-mixed-chords",
        "nine-octaves",
    ] {
        let midi = midi_import::load(&fixture(name)).unwrap();
        let r = convert(name, &Settings::default());
        r.score.validate().unwrap();
        let identities = identities(&r.score);
        assert_eq!(identities.len(), midi.notes.len(), "{name}");
        for timing in &r.timing {
            assert_eq!(
                identities[&timing.id],
                (timing.midi, timing.end - timing.start),
                "{name}, note {}",
                timing.id.0
            );
        }
    }
    assert!(midi_import::load(&fixture("malformed")).is_err());
}
#[test]
fn fillette_reconstruction_preserves_pickup_flats_and_cadential_natural() {
    let settings = Settings::default();
    let result = convert("une-jeune-fillette", &settings);
    let staff = &result.score.parts[0].staves[0];
    assert_eq!(staff.measures.len(), 13);
    assert_eq!(result.timing.len(), 36);
    assert_eq!(result.timing[0].midi, 60);
    assert_eq!(result.timing[0].start, 3 * 960);
    assert_eq!(result.timing[1].midi, 65);
    assert_eq!(result.timing[1].start, 4 * 960);
    assert_eq!(result.timing.last().unwrap().midi, 65);
    for measure in &staff.measures {
        assert_eq!(measure.key.fifths, -3);
        assert_eq!(measure.time.numerator, 4);
        assert_eq!(measure.time.denominator, 4);
    }
    let mut spellings = BTreeMap::new();
    for measure in &staff.measures {
        for voice in &measure.voices {
            for event in &voice.events {
                if let EventKind::Chord(notes) = &event.kind {
                    for note in notes {
                        spellings.insert(note.pitch.midi().unwrap(), note.pitch);
                    }
                }
            }
        }
    }
    for (midi, class) in [
        (63, PitchClass::E),
        (68, PitchClass::A),
        (70, PitchClass::B),
    ] {
        assert_eq!(spellings[&midi].class, class);
        assert_eq!(spellings[&midi].accidental, -1);
    }
    assert_eq!(spellings[&64].class, PitchClass::E);
    assert_eq!(spellings[&64].accidental, 0);
    assert_eq!(spellings[&62].accidental, 0);
    let expanded = convert("une-jeune-fillette-reprises", &settings);
    assert_eq!(expanded.timing.len(), 72);
    assert_eq!(expanded.score.parts[0].staves[0].measures.len(), 25);
}
#[test]
fn photographed_reference_preserves_its_own_melody_and_four_hollow_half_notes() {
    let settings = Settings::default();
    let result = convert("baa-baa-black-sheep-reference", &settings);
    let staff = &result.score.parts[0].staves[0];
    assert_eq!(result.score.parts[0].staves.len(), 1);
    assert_eq!(staff.measures.len(), 8);
    assert_eq!(result.timing.len(), 36);
    let expected: &[&[(u8, u32)]] = &[
        &[(60, 960), (60, 960), (67, 960), (67, 960)],
        &[(69, 480), (71, 480), (72, 480), (69, 480), (67, 1920)],
        &[(65, 960), (65, 960), (64, 960), (64, 960)],
        &[(62, 960), (62, 960), (60, 1920)],
        &[(67, 960), (67, 480), (67, 480), (65, 960), (65, 960)],
        &[(64, 960), (64, 480), (64, 480), (62, 1920)],
        &[
            (67, 960),
            (67, 480),
            (67, 480),
            (65, 480),
            (65, 480),
            (65, 480),
            (65, 480),
        ],
        &[(64, 960), (64, 480), (64, 480), (62, 1920)],
    ];
    let mut hollow = Vec::new();
    let mut squares = 0;
    for (measure, expected) in staff.measures.iter().zip(expected) {
        assert_eq!(measure.voices.len(), 1);
        let events = &measure.voices[0].events;
        assert_eq!(events.len(), expected.len());
        for (event, &(midi, length)) in events.iter().zip(*expected) {
            assert_eq!(event.duration.ticks().unwrap(), length);
            assert!(event.duration.tuplet.is_none());
            let EventKind::Chord(notes) = &event.kind else {
                panic!("The reference contains no rests");
            };
            assert_eq!(notes.len(), 1);
            let pitch = notes[0].pitch;
            assert_eq!(pitch.midi().unwrap(), midi);
            if length == 1920 {
                hollow.push(midi);
            }
            if settings.shape(pitch.octave).id.0 == "square" {
                squares += 1;
                assert_eq!(midi, 72);
                assert_eq!(settings.notes.color(pitch), "#E94B4B");
            } else {
                assert_eq!(settings.shape(pitch.octave).id.0, "circle");
            }
        }
    }
    assert_eq!(squares, 1);
    assert_eq!(hollow, [67, 60, 62, 62]);
    assert_eq!(result.timing.last().unwrap().midi, 62);
}
#[test]
fn mapping_matches_original_piano_and_accidentals_inherit_colour() {
    let settings = Settings::default();
    for (midi, shape) in [
        (60, "circle"),
        (72, "square"),
        (48, "triangle_down"),
        (36, "double_triangle_down"),
        (84, "triangle_up"),
        (96, "double_triangle_up"),
        (21, "hexagon"),
        (108, "semicircle_up"),
    ] {
        let pitch = Pitch::from_midi(midi, false);
        assert_eq!(settings.shape(pitch.octave).id.0, shape);
        if midi % 12 == 0 {
            assert_eq!(settings.notes.color(pitch), "#E94B4B");
        }
    }
    assert_eq!(settings.notes.color(Pitch::from_midi(61, false)), "#E94B4B");
    assert_eq!(settings.shape(-1).id.0, "circle");
    assert_eq!(settings.shape(9).id.0, "circle");
}
#[test]
fn appearance_changes_cannot_change_music() {
    let original = convert("two-hand-piano", &Settings::default());
    let mut changed = Settings::default();
    changed.notation.naming = Naming::Letters;
    changed.layout.preset = Preset::Large;
    changed.layout.paper = Paper::A3;
    changed.notes.colors.insert(PitchClass::C, "#123456".into());
    changed
        .octaves
        .shapes
        .insert("5".into(), notation_style::ShapeId("triangle_up".into()));
    let modified = convert("two-hand-piano", &changed);
    assert_eq!(identities(&original.score), identities(&modified.score));
    assert_eq!(
        serde_json::to_string(&original.timing).unwrap(),
        serde_json::to_string(&modified.timing).unwrap()
    );
    let source = LilyPond::default()
        .source(&modified.score, &changed)
        .unwrap();
    assert!(source.contains("paper-width = 420"));
    assert!(source.contains("data-shape . \"triangle_up\""));
}
#[test]
fn first_steps_printing_preserves_music_and_independent_polyphonic_stems() {
    let path =
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../resources/presets/first-steps.toml");
    let mut settings = Settings::load(&path).unwrap();
    let original = convert("baa-baa-black-sheep-reference", &Settings::default());
    let enlarged = convert("baa-baa-black-sheep-reference", &settings);
    assert_eq!(identities(&original.score), identities(&enlarged.score));
    assert_eq!(
        serde_json::to_string(&original.score.tempos).unwrap(),
        serde_json::to_string(&enlarged.score.tempos).unwrap()
    );
    let source = LilyPond::default()
        .source(&enlarged.score, &settings)
        .unwrap();
    assert!(source.contains("set-global-staff-size 56"));
    assert!(source.contains("\\override TimeSignature.style = #'numbered"));
    assert!(source.contains("define cs-hollow-width 0.24"));
    assert!(source.contains("data-shape . \"horizontal_oval\""));
    // Reflection in both axes rules out a rotated oval; x must remain the major axis.
    let oval = settings.shape(4);
    let numbers: Vec<f64> = oval
        .path
        .split_whitespace()
        .filter_map(|token| token.parse().ok())
        .collect();
    let points: Vec<(f64, f64)> = numbers
        .chunks_exact(2)
        .map(|pair| (pair[0], pair[1]))
        .collect();
    for &(x, y) in &points {
        assert!(points.contains(&(-x, y)));
        assert!(points.contains(&(x, -y)));
    }
    let extent = |axis: usize| {
        points
            .iter()
            .map(|&(x, y)| if axis == 0 { x.abs() } else { y.abs() })
            .fold(0.0, f64::max)
    };
    assert!(extent(0) > extent(1));
    assert_eq!(oval.stem_y, 0.0);
    assert!(source.contains("title = \"baa-baa-black-sheep-reference\""));
    let midi = midi_import::load(&fixture("baa-baa-black-sheep-reference")).unwrap();
    let titled = transcription::transcribe(
        &midi,
        &settings,
        &Options {
            title: Some("Ba ba Black Sheep".into()),
            ..Options::default()
        },
        "filename",
    )
    .unwrap();
    assert_eq!(titled.score.title, "Ba ba Black Sheep");
    assert_eq!(identities(&enlarged.score), identities(&titled.score));
    assert!(
        LilyPond::default()
            .source(&titled.score, &settings)
            .unwrap()
            .contains("title = \"Ba ba Black Sheep\"")
    );
    assert!(source.contains("\\omit BarNumber"));
    assert!(source.contains("\\stemUp"));
    assert!(!source.contains("\\tempo"));
    assert_eq!(source.matches("\\break").count(), 4);
    // The direction preference must not collapse a polyphonic staff's opposing stems.
    settings.notation.score_mode = ScoreMode::Single;
    let polyphonic = convert("polyphonic", &settings);
    let source = LilyPond::default()
        .source(&polyphonic.score, &settings)
        .unwrap();
    assert!(source.contains("\\voiceOne"));
    assert!(source.contains("\\voiceTwo"));
    assert!(!source.contains("\\stemUp"));
}
#[test]
fn manual_assignment_moves_note_without_losing_identity() {
    let midi = midi_import::load(&fixture("cross-hands")).unwrap();
    let mut settings = Settings::default();
    settings.notation.score_mode = ScoreMode::Grand;
    let original =
        transcription::transcribe(&midi, &settings, &Options::default(), "cross").unwrap();
    let id = original.timing.iter().find(|n| n.midi == 76).unwrap().id;
    assert_eq!(
        original.timing.iter().find(|n| n.id == id).unwrap().hand,
        Some(Hand::Left)
    );
    let mut options = Options::default();
    options.assignments.insert(
        id,
        Assignment {
            hand: Some(Hand::Right),
            voice: Some(VoiceId(3)),
        },
    );
    let revised = transcription::transcribe(&midi, &settings, &options, "cross").unwrap();
    let note = revised.timing.iter().find(|n| n.id == id).unwrap();
    assert_eq!(note.hand, Some(Hand::Right));
    assert_eq!(note.voice, VoiceId(3));
    assert_eq!(identities(&original.score), identities(&revised.score));
}
#[test]
fn musicxml_is_well_formed_has_unique_ids_and_balanced_voices() {
    for name in [
        "two-hand-piano",
        "dotted-tuplets",
        "ties-rests",
        "signature-tempo-changes",
    ] {
        let r = convert(name, &Settings::default());
        let xml = musicxml::export(&r.score, &Settings::default()).unwrap();
        let doc = roxmltree::Document::parse(&xml).unwrap();
        let mut ids = BTreeSet::new();
        for n in doc.descendants().filter(|n| n.has_tag_name("note")) {
            if let Some(id) = n.attribute("id") {
                assert!(ids.insert(id), "duplicate {id}");
            }
        }
        assert!(
            doc.descendants()
                .any(|n| n.has_tag_name("divisions") && n.text() == Some("960"))
        );
        for (mi, measure) in doc
            .descendants()
            .filter(|n| n.has_tag_name("measure"))
            .enumerate()
        {
            let mut cursor = 0i64;
            let mut max = 0;
            for child in measure.children().filter(|n| n.is_element()) {
                let duration = child
                    .children()
                    .find(|n| n.has_tag_name("duration"))
                    .and_then(|n| n.text())
                    .map(|s| s.parse::<i64>().unwrap())
                    .unwrap_or(0);
                if child.has_tag_name("backup") {
                    cursor -= duration;
                    assert!(cursor >= 0);
                } else if child.has_tag_name("note")
                    && !child.children().any(|n| n.has_tag_name("chord"))
                {
                    cursor += duration;
                    max = max.max(cursor);
                }
            }
            assert_eq!(
                max, r.score.parts[0].staves[0].measures[mi].length as i64,
                "{name}, measure {mi}"
            );
        }
    }
}
#[test]
fn metadata_cannot_inject_lilypond_or_svg() {
    let mut score = convert("polyphonic", &Settings::default()).score;
    score.title = "\" \\include \"/etc/passwd\" <script>alert(1)</script>".into();
    let source = LilyPond::default()
        .source(&score, &Settings::default())
        .unwrap();
    assert!(source.contains("\\\" \\\\include \\\"/etc/passwd\\\""));
    assert!(!source.contains("title = \"\" \\include"));
}
#[test]
fn original_registry_matches_published_vector_resources() {
    let file = std::fs::read_to_string(
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../resources/shapes/registry.json"),
    )
    .unwrap();
    let resources: Vec<notation_style::Shape> = serde_json::from_str(&file).unwrap();
    assert_eq!(
        serde_json::to_string(&resources).unwrap(),
        serde_json::to_string(&notation_style::builtin_shapes()).unwrap()
    );
}
#[test]
#[ignore = "Requires LilyPond 2.26+; set SOLFEGGIO4KIDS_LILYPOND if it is not in PATH"]
fn real_engraving_is_vector_with_all_nine_shapes_and_selectable_notes() {
    let settings = Settings::default();
    let r = convert("nine-octaves", &settings);
    let rendered = LilyPond::default().render(&r.score, &settings).unwrap();
    assert!(rendered.pdf.starts_with(b"%PDF-"));
    assert!(!rendered.log.contains("warning:"), "{}", rendered.log);
    let mut snapshot = BTreeMap::new();
    let mut shapes = BTreeSet::new();
    let mut ids = BTreeSet::new();
    let mut filled = false;
    let mut hollow = false;
    for svg in &rendered.pages {
        let doc = roxmltree::Document::parse(svg).unwrap();
        assert!(!doc.descendants().any(|n| n.has_tag_name("image")));
        for n in doc.descendants() {
            if let Some(shape) = n.attribute("data-shape") {
                shapes.insert(shape.to_string());
            }
            if let Some(id) = n.attribute("data-note-id") {
                ids.insert(id.parse::<u32>().unwrap());
                let shape = n.attribute("data-shape").unwrap();
                let variant = if n
                    .descendants()
                    .any(|p| p.has_tag_name("path") && p.attribute("fill") == Some("none"))
                {
                    "hollow"
                } else {
                    "filled"
                };
                snapshot.insert(
                    id.parse::<u32>().unwrap(),
                    format!("{id}:{shape}:{variant}\n"),
                );
            }
            if n.has_tag_name("path") {
                filled |= n.attribute("fill") == Some("currentColor");
                hollow |= n.attribute("fill") == Some("none");
            }
        }
    }
    assert_eq!(
        snapshot.values().cloned().collect::<String>(),
        include_str!("../fixtures/notehead-svg.snapshot")
    );
    assert_eq!(shapes.len(), 9);
    assert_eq!(ids.len(), r.timing.len());
    assert!(filled && hollow);
    let d = tempfile::tempdir().unwrap();
    rendered.export_pdf(&d.path().join("score.pdf")).unwrap();
    assert_eq!(
        rendered
            .export_svg(&d.path().join("score.svg"))
            .unwrap()
            .len(),
        rendered.pages.len()
    );
}
#[test]
#[ignore = "Requires LilyPond 2.26+"]
fn engraving_handles_triplets_chords_beams_and_signature_changes_without_warnings() {
    for name in [
        "dotted-tuplets",
        "baa-baa-black-sheep-reference",
        "two-hand-piano",
        "signature-tempo-changes",
        "ties-rests",
        "dense-mixed-chords",
    ] {
        let settings = Settings::default();
        let r = convert(name, &settings);
        let rendered = LilyPond::default().render(&r.score, &settings).unwrap();
        assert!(
            !rendered.log.contains("warning:"),
            "{name}: {}",
            rendered.log
        );
        assert!(!rendered.pages.is_empty());
        if name == "dense-mixed-chords" {
            let doc = roxmltree::Document::parse(&rendered.pages[0]).unwrap();
            let ids: BTreeSet<_> = doc
                .descendants()
                .filter_map(|n| n.attribute("data-note-id"))
                .collect();
            assert_eq!(
                ids.len(),
                r.timing.len(),
                "Every dense-chord source note must retain a selectable glyph"
            );
            let centre = |id: &str| -> (f64, f64) {
                let head = doc
                    .descendants()
                    .find(|n| n.attribute("data-note-id") == Some(id))
                    .unwrap();
                let transform = head
                    .descendants()
                    .filter_map(|n| n.attribute("transform"))
                    .find(|s| s.starts_with("translate("))
                    .unwrap();
                let values: Vec<f64> = transform
                    .trim_start_matches("translate(")
                    .trim_end_matches(')')
                    .split(',')
                    .map(|s| s.trim().parse().unwrap())
                    .collect();
                (values[0], values[1])
            };
            // The first two pitches are adjacent hollow circles. Their outlines have
            // radius 0.61 staff spaces; a centred stencil used to shift only 0.55,
            // producing visibly overlapping heads. Left-edge origins separate them.
            let (a, b) = (centre("0"), centre("1"));
            assert!(
                (a.0 - b.0).hypot(a.1 - b.1) >= 1.22,
                "Adjacent hollow noteheads overlap"
            );
            assert_eq!(r.score.parts[0].staves[1].measures[0].voices.len(), 2);
        }
    }
    let settings = Settings::load(
        &PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../resources/presets/first-steps.toml"),
    )
    .unwrap();
    let result = convert("baa-baa-black-sheep-reference", &settings);
    let rendered = LilyPond::default()
        .render(&result.score, &settings)
        .unwrap();
    assert!(!rendered.log.contains("warning:"), "{}", rendered.log);
    assert_eq!(
        rendered.pages.len(),
        2,
        "The enlarged example should occupy two unclipped pages"
    );
    for direction in [
        configuration::StemDirection::Up,
        configuration::StemDirection::Down,
    ] {
        let mut settings = settings.clone();
        settings.notation.stem_direction = direction;
        let study = convert("notehead-readability", &settings);
        let rendered = LilyPond::default().render(&study.score, &settings).unwrap();
        assert!(!rendered.log.contains("warning:"), "{}", rendered.log);
        let mut hollow = 0;
        let mut filled = 0;
        let mut ids = BTreeSet::new();
        for page in &rendered.pages {
            let doc = roxmltree::Document::parse(page).unwrap();
            for head in doc
                .descendants()
                .filter(|n| n.attribute("data-note-id").is_some())
            {
                ids.insert(
                    head.attribute("data-note-id")
                        .unwrap()
                        .parse::<u32>()
                        .unwrap(),
                );
                let outline = head
                    .descendants()
                    .find(|n| n.has_tag_name("path") && n.attribute("fill") == Some("none"));
                if let Some(outline) = outline {
                    assert_eq!(outline.attribute("stroke-width"), Some("0.2400"));
                    assert_eq!(
                        head.descendants()
                            .filter(|n| n.has_tag_name("path"))
                            .count(),
                        1,
                        "A hollow head must have only its outline, without an opaque backing path"
                    );
                    hollow += 1;
                } else {
                    assert!(
                        head.descendants().any(|n| n.has_tag_name("path")
                            && n.attribute("stroke-width") == Some("0.1200"))
                    );
                    filled += 1;
                }
            }
        }
        assert_eq!(ids.len(), 13);
        assert_eq!(
            hollow, 8,
            "A whole note, two half notes and five chord heads stay hollow"
        );
        assert_eq!(filled, 5);
    }
}
