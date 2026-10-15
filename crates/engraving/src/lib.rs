//! Replaceable professional engraving and a shared conversion entry point for CLI and desktop.
pub mod lilypond;
pub mod musicxml;
use configuration::Settings;
use music_core::Score;
use std::{fs, io::Write, path::Path};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum EngravingError {
    #[error("{0}")]
    Invalid(String),
    #[error("Engraving I/O: {0}")]
    Io(#[from] std::io::Error),
    #[error(
        "LilyPond could not be started. Install LilyPond 2.26 or newer, or set SOLFEGGIO4KIDS_LILYPOND to its executable. Details: {0}"
    )]
    Missing(String),
    #[error("LilyPond failed: {0}")]
    Backend(String),
    #[error("Engraving exceeded the {0}-second time limit; try a shorter score or fewer tracks.")]
    Timeout(u64),
}
pub struct RenderedScore {
    pub pdf: Vec<u8>,
    pub pages: Vec<String>,
    pub source: String,
    pub log: String,
}
pub trait Engraver {
    fn source(&self, score: &Score, settings: &Settings) -> Result<String, EngravingError>;
    fn render(&self, score: &Score, settings: &Settings) -> Result<RenderedScore, EngravingError>;
}
/// Import notation directly, or transcribe performance data when the input is MIDI.
/// MusicXML pitches and rhythms never pass through MIDI spelling or quantization.
pub fn import_score(
    path: &Path,
    settings: &Settings,
    options: &transcription::Options,
) -> Result<transcription::TranscriptionResult, String> {
    let extension = path
        .extension()
        .and_then(|value| value.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();
    if extension == "mxl" {
        return Err(
            "Export an uncompressed MusicXML (.musicxml) file; compressed .mxl is not supported"
                .into(),
        );
    }
    if extension != "musicxml" && extension != "xml" {
        return import_and_transcribe(path, settings, options).map(|(_, result)| result);
    }
    settings.validate().map_err(|error| error.to_string())?;
    if !options.tracks.is_empty()
        || !options.assignments.is_empty()
        || !options.durations.is_empty()
    {
        return Err("Track selection and duration/hand/voice corrections apply to MIDI input; edit the MusicXML score in your notation editor".into());
    }
    if settings.notation.key_override.is_some() {
        return Err("MusicXML retains its written key signatures; remove the MIDI key override from the selected profile".into());
    }
    if options
        .title
        .as_ref()
        .is_some_and(|title| title.chars().count() > 160 || title.chars().any(char::is_control))
    {
        return Err("Score title must contain at most 160 printable characters".into());
    }
    let mut score = musicxml_import::load(path).map_err(|error| error.to_string())?;
    if let Some(title) = options.title.as_ref().map(|title| title.trim())
        && !title.is_empty()
    {
        score.title = title.to_owned();
    }
    Ok(transcription::TranscriptionResult {
        score,
        timing: vec![],
    })
}
pub fn import_and_transcribe(
    path: &Path,
    settings: &Settings,
    options: &transcription::Options,
) -> Result<
    (
        midi_import::ImportedMidi,
        transcription::TranscriptionResult,
    ),
    String,
> {
    let midi = midi_import::load(path).map_err(|e| e.to_string())?;
    let title = path
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("Untitled score");
    let result =
        transcription::transcribe(&midi, settings, options, title).map_err(|e| e.to_string())?;
    Ok((midi, result))
}
pub fn write_atomic(path: &Path, data: &[u8]) -> Result<(), EngravingError> {
    let parent = path
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    fs::create_dir_all(parent)?;
    let mut file = tempfile::NamedTempFile::new_in(parent)?;
    file.write_all(data)?;
    file.as_file().sync_all()?;
    file.persist(path).map_err(|e| e.error)?;
    Ok(())
}
impl RenderedScore {
    pub fn export_pdf(&self, path: &Path) -> Result<(), EngravingError> {
        write_atomic(path, &self.pdf)
    }
    /// Multipage SVGs use stem-1.svg, stem-2.svg, ...; a single page uses the chosen path.
    pub fn export_svg(&self, path: &Path) -> Result<Vec<std::path::PathBuf>, EngravingError> {
        let mut paths = vec![];
        for (i, page) in self.pages.iter().enumerate() {
            let p = if self.pages.len() == 1 {
                path.to_owned()
            } else {
                path.with_file_name(format!(
                    "{}-{}.svg",
                    path.file_stem().and_then(|s| s.to_str()).unwrap_or("score"),
                    i + 1
                ))
            };
            write_atomic(&p, page.as_bytes())?;
            paths.push(p);
        }
        Ok(paths)
    }
}
