use std::{path::PathBuf, process::Command};
fn fixture(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../tests/fixtures")
        .join(name)
}
fn cli(dir: &std::path::Path) -> Command {
    let mut c = Command::new(env!("CARGO_BIN_EXE_solfeggio4kids"));
    c.env("XDG_CONFIG_HOME", dir.join("config"));
    c
}
#[test]
fn command_examples_accept_uppercase_paper_and_export_interoperable_piano() {
    let dir = tempfile::tempdir().unwrap();
    let output = dir.path().join("piano.musicxml");
    let result = cli(dir.path())
        .arg("convert")
        .arg(fixture("two-hand-piano.mid"))
        .args([
            "--mode",
            "grand",
            "--title",
            "Ba ba Black Sheep",
            "--paper",
            "A4",
            "--profile",
            "original-piano",
            "--output",
        ])
        .arg(&output)
        .output()
        .unwrap();
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    let xml = std::fs::read_to_string(output).unwrap();
    assert!(xml.contains("<staves>2</staves>"));
    assert!(xml.contains("<work-title>Ba ba Black Sheep</work-title>"));
    assert!(xml.contains("#E94B4B"));
}
#[test]
fn malformed_input_has_a_useful_error_and_no_output() {
    let dir = tempfile::tempdir().unwrap();
    let output = dir.path().join("bad.musicxml");
    let error_report = dir.path().join("conversion-error.json");
    let result = cli(dir.path())
        .arg("convert")
        .arg(fixture("malformed.mid"))
        .arg("--output")
        .arg(&output)
        .arg("--error-report")
        .arg(&error_report)
        .output()
        .unwrap();
    assert!(!result.status.success());
    assert!(String::from_utf8_lossy(&result.stderr).contains("Invalid MIDI"));
    assert!(!output.exists());
    let diagnostic: serde_json::Value =
        serde_json::from_slice(&std::fs::read(error_report).unwrap()).unwrap();
    assert!(
        diagnostic["error"]
            .as_str()
            .unwrap()
            .contains("Invalid MIDI")
    );
}
#[test]
fn defaults_and_profile_validation_roundtrip_and_reject_invalid_edits() {
    let dir = tempfile::tempdir().unwrap();
    let output = dir.path().join("settings.toml");
    assert!(
        cli(dir.path())
            .args(["defaults", "--output"])
            .arg(&output)
            .status()
            .unwrap()
            .success()
    );
    assert!(
        cli(dir.path())
            .args(["profiles", "validate"])
            .arg(&output)
            .status()
            .unwrap()
            .success()
    );
    let text = std::fs::read_to_string(&output)
        .unwrap()
        .replace("#E94B4B", "bad colour");
    std::fs::write(&output, text).unwrap();
    let result = cli(dir.path())
        .args(["profiles", "validate"])
        .arg(&output)
        .output()
        .unwrap();
    assert!(!result.status.success());
    assert!(String::from_utf8_lossy(&result.stderr).contains("#RRGGBB"));
}

#[test]
fn profile_import_uses_the_renamed_configuration_directory() {
    let dir = tempfile::tempdir().unwrap();
    let source = dir.path().join("profile.toml");
    configuration::Settings::default().save(&source).unwrap();
    let result = cli(dir.path())
        .args(["profiles", "import"])
        .arg(&source)
        .arg("my-piano")
        .output()
        .unwrap();
    assert!(result.status.success());
    assert!(
        dir.path()
            .join("config/solfeggio4kids/profiles/my-piano.toml")
            .is_file()
    );
    let profiles = cli(dir.path()).args(["profiles", "list"]).output().unwrap();
    assert!(profiles.status.success());
    assert!(String::from_utf8_lossy(&profiles.stdout).contains("my-piano"));
}

#[test]
fn musicxml_conversion_preserves_written_flats_without_midi_respellings() {
    let dir = tempfile::tempdir().unwrap();
    let source = dir.path().join("written-score.musicxml");
    std::fs::write(
        &source,
        r#"<?xml version="1.0"?>
<score-partwise version="4.0">
<work><work-title>Written flats</work-title></work>
<part-list><score-part id="P1"><part-name>Piano</part-name></score-part></part-list>
<part id="P1"><measure number="1"><attributes><divisions>1</divisions>
<key><fifths>-1</fifths><mode>major</mode></key>
<time><beats>4</beats><beat-type>4</beat-type></time>
<clef><sign>G</sign><line>2</line></clef></attributes>
<note><pitch><step>B</step><alter>-1</alter><octave>4</octave></pitch><duration>1</duration><type>quarter</type></note>
<note><pitch><step>C</step><octave>5</octave></pitch><duration>1</duration><type>quarter</type></note>
<note><pitch><step>D</step><octave>5</octave></pitch><duration>1</duration><type>quarter</type></note>
<note><pitch><step>E</step><alter>-1</alter><octave>5</octave></pitch><duration>1</duration><type>quarter</type><accidental>flat</accidental></note>
</measure></part></score-partwise>"#,
    )
    .unwrap();
    let output = dir.path().join("written-score.ly");
    let report = dir.path().join("report.json");
    let result = cli(dir.path())
        .arg("convert")
        .arg(&source)
        .args(["--profile", "first-steps", "--output"])
        .arg(&output)
        .arg("--report")
        .arg(&report)
        .output()
        .unwrap();
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    let lilypond = std::fs::read_to_string(output).unwrap();
    assert!(lilypond.contains("\\key f \\major"));
    assert!(lilypond.contains("bes'"));
    assert!(lilypond.contains("ees''"));
    assert!(!lilypond.contains("ais'"));
    assert!(!lilypond.contains("dis''"));
    let report: serde_json::Value =
        serde_json::from_slice(&std::fs::read(report).unwrap()).unwrap();
    assert_eq!(report["timing"].as_array().unwrap().len(), 0);
    assert_eq!(report["score"]["title"], "Written flats");
}
