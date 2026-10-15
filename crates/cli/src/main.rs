use clap::{Parser, Subcommand, ValueEnum};
use configuration::{Paper, Preset, ScoreMode, Settings};
use engraving::{Engraver, lilypond::LilyPond};
use std::{io::Read, path::PathBuf, process::ExitCode};
#[derive(Parser)]
#[command(
    name = "solfeggio4kids",
    version,
    about = "Solfeggio4Kids — offline, colourful sheet music for learning piano"
)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}
#[derive(Subcommand)]
enum Command {
    /// Convert MIDI or uncompressed MusicXML to PDF, SVG, MusicXML, LilyPond or JSON.
    Convert {
        input: PathBuf,
        /// Printed score title; defaults to the input filename.
        #[arg(long)]
        title: Option<String>,
        #[arg(long)]
        profile: Option<String>,
        #[arg(long)]
        config: Option<PathBuf>,
        #[arg(long, value_enum)]
        mode: Option<Mode>,
        #[arg(long, value_enum)]
        preset: Option<LayoutPreset>,
        #[arg(long, value_enum, ignore_case = true)]
        paper: Option<PaperSize>,
        #[arg(long)]
        portrait: bool,
        #[arg(long, short)]
        output: PathBuf,
        /// Zero-based MIDI track indices, comma separated; omitted selects all.
        #[arg(long, value_delimiter = ',')]
        tracks: Vec<u16>,
        #[arg(long)]
        song_overrides: Option<PathBuf>,
        /// JSON file containing the GUI's tracks, assignments and duration corrections.
        #[arg(long)]
        corrections: Option<PathBuf>,
        /// Write matching SVG pages beside a PDF in the same engraving pass.
        #[arg(long)]
        also_svg: bool,
        /// Write the intermediate score, timing and warnings as JSON.
        #[arg(long)]
        report: Option<PathBuf>,
        /// Write a machine-readable {"error": "..."} diagnostic if conversion fails.
        #[arg(long)]
        error_report: Option<PathBuf>,
    },
    Profiles {
        #[command(subcommand)]
        action: Profiles,
    },
    /// Inspect MIDI tracks, timing and import warnings as JSON.
    Inspect { input: PathBuf },
    /// Write a factory default profile, without reading user preferences.
    Defaults {
        #[arg(long, short)]
        output: PathBuf,
    },
    /// Report the configured engraving executable and run its version check.
    Doctor,
}
#[derive(Clone, Copy, ValueEnum)]
enum Mode {
    Auto,
    Single,
    Grand,
}
#[derive(Clone, Copy, ValueEnum)]
enum LayoutPreset {
    Large,
    Intermediate,
    Compact,
}
#[derive(Clone, Copy, ValueEnum)]
enum PaperSize {
    A4,
    A3,
    Letter,
}
#[derive(Subcommand)]
enum Profiles {
    List,
    Validate { path: PathBuf },
    Export { name: String, output: PathBuf },
    Import { path: PathBuf, name: String },
}
fn run(cli: Cli) -> Result<(), String> {
    match cli.command {
        Command::Convert {
            input,
            title,
            profile,
            config,
            mode,
            preset,
            paper,
            portrait,
            output,
            tracks,
            song_overrides,
            corrections,
            also_svg,
            report,
            error_report: _,
        } => {
            if mode.is_some()
                && input
                    .extension()
                    .and_then(|extension| extension.to_str())
                    .is_some_and(|extension| {
                        extension.eq_ignore_ascii_case("musicxml")
                            || extension.eq_ignore_ascii_case("xml")
                    })
            {
                return Err("MusicXML keeps its written staves; omit --mode and edit the staff arrangement in your notation editor".into());
            }
            let mut settings = if let Some(path) = config {
                Settings::load(&path)
            } else if let Some(name) = profile {
                configuration::load_profile(&name)
            } else {
                configuration::user_settings()
            }
            .map_err(|e| e.to_string())?;
            if let Some(path) = song_overrides {
                settings = settings
                    .with_song_override(&path)
                    .map_err(|e| e.to_string())?;
            }
            if let Some(mode) = mode {
                settings.notation.score_mode = match mode {
                    Mode::Auto => ScoreMode::Auto,
                    Mode::Single => ScoreMode::Single,
                    Mode::Grand => ScoreMode::Grand,
                };
            }
            if let Some(preset) = preset {
                settings.layout.preset = match preset {
                    LayoutPreset::Large => Preset::Large,
                    LayoutPreset::Intermediate => Preset::Intermediate,
                    LayoutPreset::Compact => Preset::Compact,
                };
            }
            if let Some(paper) = paper {
                settings.layout.paper = match paper {
                    PaperSize::A4 => Paper::A4,
                    PaperSize::A3 => Paper::A3,
                    PaperSize::Letter => Paper::Letter,
                };
            }
            if portrait {
                settings.layout.orientation = configuration::Orientation::Portrait;
            }
            settings.validate().map_err(|e| e.to_string())?;
            let mut options = if let Some(path) = corrections {
                let file = std::fs::File::open(path).map_err(|e| e.to_string())?;
                if !file.metadata().map_err(|e| e.to_string())?.is_file() {
                    return Err("Choose a regular corrections JSON file".into());
                }
                let mut text = String::new();
                file.take(1024 * 1024 + 1)
                    .read_to_string(&mut text)
                    .map_err(|e| e.to_string())?;
                if text.len() > 1024 * 1024 {
                    return Err("Corrections file exceeds 1 MiB".into());
                }
                serde_json::from_str::<transcription::Options>(&text).map_err(|e| e.to_string())?
            } else {
                transcription::Options::default()
            };
            if !tracks.is_empty() {
                options.tracks = tracks;
            }
            if title.is_some() {
                options.title = title;
                settings.layout.show_title = true;
            }
            eprintln!("Reading {}…", input.display());
            let result = engraving::import_score(&input, &settings, &options)?;
            if let Some(path) = report {
                let data = serde_json::to_vec_pretty(&result).map_err(|e| e.to_string())?;
                engraving::write_atomic(&path, &data).map_err(|e| e.to_string())?;
            }
            for warning in &result.score.warnings {
                eprintln!("Warning [{}]: {}", warning.code, warning.message);
            }
            let extension = output
                .extension()
                .and_then(|s| s.to_str())
                .unwrap_or("")
                .to_lowercase();
            match extension.as_str() {
                "musicxml" | "xml" => {
                    let xml = engraving::musicxml::export(&result.score, &settings)
                        .map_err(|e| e.to_string())?;
                    engraving::write_atomic(&output, xml.as_bytes()).map_err(|e| e.to_string())?;
                }
                "json" => {
                    let bytes = serde_json::to_vec_pretty(&result).map_err(|e| e.to_string())?;
                    engraving::write_atomic(&output, &bytes).map_err(|e| e.to_string())?;
                }
                "ly" => {
                    let source = LilyPond::default()
                        .source(&result.score, &settings)
                        .map_err(|e| e.to_string())?;
                    engraving::write_atomic(&output, source.as_bytes())
                        .map_err(|e| e.to_string())?;
                }
                "pdf" | "svg" => {
                    eprintln!("Engraving vector pages with LilyPond…");
                    let rendered = LilyPond::default()
                        .render(&result.score, &settings)
                        .map_err(|e| e.to_string())?;
                    if rendered.log.contains("warning:") {
                        eprintln!(
                            "Engraving warnings:\n{}",
                            rendered
                                .log
                                .lines()
                                .filter(|line| line.contains("warning:"))
                                .collect::<Vec<_>>()
                                .join("\n")
                        );
                    }
                    if extension == "pdf" {
                        rendered.export_pdf(&output).map_err(|e| e.to_string())?;
                    } else {
                        for p in rendered.export_svg(&output).map_err(|e| e.to_string())? {
                            eprintln!("SVG: {}", p.display());
                        }
                    }
                    if also_svg && extension == "pdf" {
                        rendered
                            .export_svg(&output.with_extension("svg"))
                            .map_err(|e| e.to_string())?;
                    }
                    eprintln!("{} page(s)", rendered.pages.len());
                }
                _ => {
                    return Err(
                        "Output extension must be .pdf, .svg, .musicxml, .ly or .json".into(),
                    );
                }
            }
            println!("Saved {}", output.display());
        }
        Command::Profiles { action } => match action {
            Profiles::List => {
                for name in configuration::list_profiles().map_err(|e| e.to_string())? {
                    println!("{name}");
                }
            }
            Profiles::Validate { path } => {
                let s = Settings::load(&path).map_err(|e| e.to_string())?;
                println!("Valid schema {} profile: {}", s.schema_version, s.profile);
            }
            Profiles::Export { name, output } => configuration::load_profile(&name)
                .and_then(|s| s.save(&output))
                .map_err(|e| e.to_string())?,
            Profiles::Import { path, name } => {
                let s = Settings::load(&path).map_err(|e| e.to_string())?;
                s.save(&configuration::profile_path(&name).map_err(|e| e.to_string())?)
                    .map_err(|e| e.to_string())?;
            }
        },
        Command::Inspect { input } => println!(
            "{}",
            serde_json::to_string_pretty(&midi_import::load(&input).map_err(|e| e.to_string())?)
                .map_err(|e| e.to_string())?
        ),
        Command::Defaults { output } => {
            if output.extension().is_some_and(|e| e == "json") {
                let bytes =
                    serde_json::to_vec_pretty(&Settings::default()).map_err(|e| e.to_string())?;
                engraving::write_atomic(&output, &bytes).map_err(|e| e.to_string())?;
            } else {
                Settings::default()
                    .save(&output)
                    .map_err(|e| e.to_string())?;
            }
        }
        Command::Doctor => {
            let backend = LilyPond::default();
            println!("Engraver: {}", backend.executable.display());
            let out = std::process::Command::new(&backend.executable)
                .arg("--version")
                .output()
                .map_err(|e| {
                    format!("Install LilyPond 2.26+ or set SOLFEGGIO4KIDS_LILYPOND: {e}")
                })?;
            if !out.status.success() {
                return Err("LilyPond version check failed".into());
            }
            print!("{}", String::from_utf8_lossy(&out.stdout));
            println!(
                "Configuration: {}",
                configuration::settings_path()
                    .map_err(|e| e.to_string())?
                    .display()
            );
        }
    }
    Ok(())
}
fn main() -> ExitCode {
    let cli = Cli::parse();
    let error_report = match &cli.command {
        Command::Convert { error_report, .. } => error_report.clone(),
        _ => None,
    };
    match run(cli) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("Error: {error}");
            if let Some(path) = error_report {
                let diagnostic = serde_json::json!({ "error": error });
                if let Err(report_error) =
                    engraving::write_atomic(&path, diagnostic.to_string().as_bytes())
                {
                    eprintln!("Could not write diagnostic report: {report_error}");
                }
            }
            ExitCode::FAILURE
        }
    }
}
