//! Thin desktop adapter. All musical transformations are performed by workspace libraries.
mod appearance;

use configuration::Settings;
use engraving::{Engraver, RenderedScore, lilypond::LilyPond};
use midi_import::{ImportedMidi, TrackInfo};
use music_core::{EventKind, Pitch, Score, Warning};
use serde::Serialize;
use std::{
    io::Read,
    path::{Path, PathBuf},
    sync::{Arc, Mutex},
};
use tauri::State;
use transcription::{Options, TimingPreview};

#[derive(Clone)]
struct Document {
    generation: u64,
    path: PathBuf,
    midi: ImportedMidi,
}
struct Cache {
    key: u64,
    rendered: RenderedScore,
    musicxml: String,
}
#[derive(Default)]
struct Session {
    generation: u64,
    document: Option<Document>,
    cache: Option<Cache>,
}
#[derive(Default)]
pub struct DesktopState {
    session: Arc<Mutex<Session>>,
    render_gate: Arc<Mutex<()>>,
}
#[derive(Serialize)]
struct Bootstrap {
    settings: Settings,
    defaults: Settings,
    shapes: Vec<notation_style::Shape>,
    profiles: Vec<String>,
}
#[derive(Serialize)]
struct Opened {
    path: PathBuf,
    tracks: Vec<TrackInfo>,
    warnings: Vec<Warning>,
    options: Options,
}
#[derive(Serialize)]
struct Preview {
    key: u64,
    pages: Vec<String>,
    timing: Vec<TimingPreview>,
    spellings: std::collections::BTreeMap<u32, Pitch>,
    warnings: Vec<Warning>,
    staves: usize,
    measures: usize,
    engraving_warnings: Vec<String>,
}
// Display the spelling chosen by transcription, including key-signature flats.
// MIDI pitch numbers alone cannot distinguish B-flat from A-sharp.
fn score_spellings(score: &Score) -> std::collections::BTreeMap<u32, Pitch> {
    score
        .parts
        .iter()
        .flat_map(|part| &part.staves)
        .flat_map(|staff| &staff.measures)
        .flat_map(|measure| &measure.voices)
        .flat_map(|voice| &voice.events)
        .filter_map(|event| match &event.kind {
            EventKind::Chord(notes) => Some(notes),
            EventKind::Rest => None,
        })
        .flatten()
        .map(|note| (note.id.0, note.pitch))
        .collect()
}
#[tauri::command]
fn bootstrap() -> Result<Bootstrap, String> {
    let settings = configuration::user_settings().map_err(|e| e.to_string())?;
    Ok(Bootstrap {
        shapes: settings.shapes(),
        settings,
        defaults: Settings::default(),
        profiles: configuration::list_profiles().map_err(|e| e.to_string())?,
    })
}
#[tauri::command]
fn factory_defaults() -> Settings {
    Settings::default()
}
#[tauri::command]
fn save_settings(settings: Settings) -> Result<(), String> {
    settings
        .save(&configuration::settings_path().map_err(|e| e.to_string())?)
        .map_err(|e| e.to_string())
}
#[tauri::command]
fn load_profile(name: String) -> Result<Settings, String> {
    configuration::load_profile(&name).map_err(|e| e.to_string())
}
#[tauri::command]
fn save_profile(
    name: String,
    settings: Settings,
    previous: Option<String>,
) -> Result<Vec<String>, String> {
    let path = configuration::profile_path(&name).map_err(|e| e.to_string())?;
    if previous.as_deref() != Some(&name) && path.exists() {
        return Err("A profile with this filename already exists; choose another name.".into());
    }
    settings.save(&path).map_err(|e| e.to_string())?;
    if let Some(old) = previous.filter(|old| old != &name) {
        let old_path = configuration::profile_path(&old).map_err(|e| e.to_string())?;
        if old_path.exists() {
            std::fs::remove_file(old_path).map_err(|e| e.to_string())?;
        }
    }
    configuration::list_profiles().map_err(|e| e.to_string())
}
#[tauri::command]
fn import_profile(path: PathBuf) -> Result<Settings, String> {
    Settings::load(&path).map_err(|e| e.to_string())
}
#[tauri::command]
fn export_profile(path: PathBuf, settings: Settings) -> Result<(), String> {
    settings.save(&path).map_err(|e| e.to_string())
}
#[tauri::command]
async fn open_midi(path: PathBuf, state: State<'_, DesktopState>) -> Result<Opened, String> {
    let shared = state.session.clone();
    tauri::async_runtime::spawn_blocking(move || {
        let mut midi = midi_import::load(&path).map_err(|e| e.to_string())?;
        let (options, recovery_warning) = match load_song_options(&path) {
            Ok(options) => (options, None),
            Err(error) => (Options::default(), Some(Warning::new("saved-corrections", format!("Saved corrections could not be read; automatic assignments are shown. {error}")))),
        };
        if let Some(warning) = recovery_warning { midi.warnings.push(warning); }
        let response = Opened {
            path: path.clone(),
            tracks: midi.tracks.clone(),
            warnings: midi.warnings.clone(),
            options,
        };
        let mut session = shared.lock().map_err(|_| "Document state is unavailable")?;
        session.generation += 1;
        session.document = Some(Document {
            generation: session.generation,
            path,
            midi,
        });
        session.cache = None;
        Ok(response)
    })
    .await
    .map_err(|e| e.to_string())?
}
#[tauri::command]
async fn render_document(
    settings: Settings,
    options: Options,
    request: u64,
    state: State<'_, DesktopState>,
) -> Result<Preview, String> {
    let document = state
        .session
        .lock()
        .map_err(|_| "Document state is unavailable")?
        .document
        .clone()
        .ok_or("Open a MIDI file first")?;
    let shared = state.session.clone();
    let gate = state.render_gate.clone();
    tauri::async_runtime::spawn_blocking(move || {
        let _guard = gate.lock().map_err(|_| "Engraving state is unavailable")?;
        let title = document
            .path
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("Untitled score");
        let result = transcription::transcribe(&document.midi, &settings, &options, title)
            .map_err(|e| e.to_string())?;
        let rendered = LilyPond::default()
            .render(&result.score, &settings)
            .map_err(|e| e.to_string())?;
        let musicxml =
            engraving::musicxml::export(&result.score, &settings).map_err(|e| e.to_string())?;
        let staves = result.score.parts.iter().map(|p| p.staves.len()).sum();
        let measures = result.score.parts[0].staves[0].measures.len();
        let engraving_warnings = rendered
            .log
            .lines()
            .filter(|line| line.contains("warning:"))
            .map(String::from)
            .collect::<std::collections::BTreeSet<_>>()
            .into_iter()
            .collect();
        let response = Preview {
            key: request,
            pages: rendered.pages.clone(),
            spellings: score_spellings(&result.score),
            timing: result.timing,
            warnings: result.score.warnings,
            staves,
            measures,
            engraving_warnings,
        };
        let mut session = shared.lock().map_err(|_| "Document state is unavailable")?;
        if session
            .document
            .as_ref()
            .is_none_or(|d| d.generation != document.generation)
        {
            return Err(
                "A different file was opened during engraving; refresh the preview.".into(),
            );
        }
        // Persist before replacing the cache: a persistence failure leaves the old
        // preview/export pair intact and is reported to the user.
        save_song_options(&document.path, &options)?;
        session.cache = Some(Cache {
            key: request,
            rendered,
            musicxml,
        });
        Ok(response)
    })
    .await
    .map_err(|e| e.to_string())?
}
#[tauri::command]
fn export_document(
    path: PathBuf,
    format: String,
    key: u64,
    state: State<'_, DesktopState>,
) -> Result<Vec<PathBuf>, String> {
    let session = state
        .session
        .lock()
        .map_err(|_| "Document state is unavailable")?;
    let cache = session
        .cache
        .as_ref()
        .filter(|c| c.key == key)
        .ok_or("Preview has changed; wait for it to finish before exporting")?;
    match format.as_str() {
        "pdf" => cache.rendered.export_pdf(&path).map(|_| vec![path]),
        "svg" => cache.rendered.export_svg(&path),
        "musicxml" => engraving::write_atomic(&path, cache.musicxml.as_bytes()).map(|_| vec![path]),
        _ => return Err("Unknown export format".into()),
    }
    .map_err(|e| e.to_string())
}
#[tauri::command]
fn print_document(key: u64, state: State<'_, DesktopState>) -> Result<(), String> {
    let session = state
        .session
        .lock()
        .map_err(|_| "Document state is unavailable")?;
    let cache = session
        .cache
        .as_ref()
        .filter(|c| c.key == key)
        .ok_or("Wait for the preview to finish")?;
    let path = configuration::config_dir()
        .map_err(|e| e.to_string())?
        .join("print-preview.pdf");
    cache
        .rendered
        .export_pdf(&path)
        .map_err(|e| e.to_string())?;
    #[cfg(target_os = "linux")]
    let mut command = std::process::Command::new("xdg-open");
    #[cfg(target_os = "macos")]
    let mut command = std::process::Command::new("open");
    #[cfg(target_os = "windows")]
    let mut command = {
        let mut c = std::process::Command::new("explorer");
        c
    };
    command.arg(path).spawn().map_err(|e| {
        format!("Could not open the PDF viewer: {e}. Export the PDF and open it manually.")
    })?;
    Ok(())
}
fn song_options_path(path: &Path) -> Result<PathBuf, String> {
    let canonical = path.canonicalize().map_err(|e| e.to_string())?;
    // Stable FNV-1a filename. These files contain local corrections, never executable code.
    let mut hash = 0xcbf29ce484222325u64;
    let file = std::fs::File::open(path).map_err(|e| e.to_string())?;
    let mut bytes = Vec::new();
    file.take(midi_import::MAX_BYTES as u64 + 1)
        .read_to_end(&mut bytes)
        .map_err(|e| e.to_string())?;
    if bytes.len() > midi_import::MAX_BYTES {
        return Err(
            "The MIDI file changed and now exceeds 16 MiB; reopen it after reducing its size."
                .into(),
        );
    }
    for byte in canonical.to_string_lossy().bytes().chain(bytes) {
        hash = (hash ^ u64::from(byte)).wrapping_mul(0x100000001b3);
    }
    Ok(configuration::config_dir()
        .map_err(|e| e.to_string())?
        .join("songs")
        .join(format!("{hash:016x}.json")))
}
fn load_song_options(path: &Path) -> Result<Options, String> {
    let path = song_options_path(path)?;
    if !path.exists() {
        return Ok(Options::default());
    }
    if std::fs::metadata(&path).map_err(|e| e.to_string())?.len() > 1024 * 1024 {
        return Err("Saved song corrections exceed 1 MiB".into());
    }
    serde_json::from_slice(&std::fs::read(path).map_err(|e| e.to_string())?)
        .map_err(|e| e.to_string())
}
fn save_song_options(path: &Path, options: &Options) -> Result<(), String> {
    let path = song_options_path(path)?;
    let data = serde_json::to_vec_pretty(options).map_err(|e| e.to_string())?;
    engraving::write_atomic(&path, &data).map_err(|e| e.to_string())
}
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .manage(DesktopState::default())
        .manage(appearance::SystemAppearance::default())
        .setup(|app| {
            appearance::install(app);
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            appearance::system_appearance,
            bootstrap,
            factory_defaults,
            save_settings,
            load_profile,
            save_profile,
            import_profile,
            export_profile,
            open_midi,
            render_document,
            export_document,
            print_document
        ])
        .run(tauri::generate_context!())
        .expect("Could not start Solfeggio4Kids desktop runtime");
}
