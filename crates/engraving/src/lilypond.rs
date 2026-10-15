use crate::{Engraver, EngravingError, RenderedScore};
use configuration::{AccidentalPolicy, Naming, Settings, StemDirection};
use music_core::*;
use notation_style::rgb;
use std::{
    fs,
    io::Read,
    path::{Path, PathBuf},
    process::{Command, Stdio},
    thread,
    time::{Duration, Instant},
};

#[derive(Debug, Clone)]
pub struct LilyPond {
    pub executable: PathBuf,
    pub timeout: Duration,
}
impl Default for LilyPond {
    fn default() -> Self {
        Self {
            executable: std::env::var_os("SOLFEGGIO4KIDS_LILYPOND")
                .map(PathBuf::from)
                .unwrap_or_else(|| "lilypond".into()),
            timeout: Duration::from_secs(90),
        }
    }
}
fn quoted(s: &str) -> String {
    let mut out = String::from("\"");
    for c in s.chars().filter(|c| !c.is_control()) {
        if c == '"' || c == '\\' {
            out.push('\\');
        }
        out.push(c);
    }
    out.push('"');
    out
}
fn scheme_shapes(settings: &Settings) -> String {
    let mut text = String::from("#(define cs-shapes '(\n");
    for shape in settings.shapes() {
        text += &format!(" ({} ({}) {})\n", shape.id.0, shape.path, shape.stem_y);
    }
    text += "))\n";
    text += &format!("#(define cs-scale {})\n", settings.layout.note_scale);
    text += &format!(
        "#(define cs-hollow-width {})\n",
        settings.layout.hollow_outline_width
    );
    text += r#"#(define (cs-notehead shape)
   (lambda (grob)
     (let* ((path (cadr (assq shape cs-shapes)))
            (filled (> (ly:grob-property grob 'duration-log) 1))
            (stencil (make-path-stencil path (* (if filled 0.12 cs-hollow-width) cs-scale) cs-scale cs-scale filled)))
       ; LilyPond's second/unison head displacement assumes a left-edge origin.
       ; Keep registry paths centred for reuse, then normalize the engraving glyph.
       (ly:stencil-translate-axis stencil (- (car (ly:stencil-extent stencil X))) X))))
"#;
    text
}
fn pitch_name(pitch: Pitch) -> String {
    let accidental = match pitch.accidental {
        -2 => "eses",
        -1 => "es",
        1 => "is",
        2 => "isis",
        _ => "",
    };
    let octave = i16::from(pitch.octave) - 3;
    format!(
        "{}{}{}",
        pitch.class.name(false).to_lowercase(),
        accidental,
        if octave >= 0 {
            "'".repeat(octave as usize)
        } else {
            ",".repeat((-octave) as usize)
        }
    )
}
fn key_name(key: KeySignature) -> String {
    let major = [
        "ces", "ges", "des", "aes", "ees", "bes", "f", "c", "g", "d", "a", "e", "b", "fis", "cis",
    ];
    let minor = [
        "aes", "ees", "bes", "f", "c", "g", "d", "a", "e", "b", "fis", "cis", "gis", "dis", "ais",
    ];
    format!(
        "\\key {} \\{}",
        if key.minor { minor } else { major }[(key.fifths + 7) as usize],
        if key.minor { "minor" } else { "major" }
    )
}
fn note(n: &Note, settings: &Settings) -> Result<String, EngravingError> {
    let shape = settings.shape(n.pitch.octave);
    let [r, g, b] =
        rgb(settings.notes.color(n.pitch)).map_err(|e| EngravingError::Invalid(e.to_string()))?;
    Ok(format!(
        "\\tweak stencil #(cs-notehead '{}) \\tweak stem-attachment #'(1 . {}) \\tweak color #(rgb-color {r:.6} {g:.6} {b:.6}) \\tweak output-attributes #'((data-note-id . \"{}\") (data-shape . \"{}\")) {}{}",
        shape.id.0,
        shape.stem_y,
        n.id.0,
        shape.id.0,
        pitch_name(n.pitch),
        if n.tie_to { "~" } else { "" }
    ))
}
fn event(e: &Event, settings: &Settings) -> Result<String, EngravingError> {
    let duration = format!(
        "{}{}",
        e.duration.denominator,
        ".".repeat(e.duration.dots as usize)
    );
    let mut text = match &e.kind {
        EventKind::Rest => format!("r{duration}"),
        EventKind::Chord(notes) => format!(
            "<{}>{duration}",
            notes
                .iter()
                .map(|n| note(n, settings))
                .collect::<Result<Vec<_>, _>>()?
                .join(" ")
        ),
    };
    text += match e.beam {
        Beam::Begin => "[",
        Beam::End => "]",
        _ => "",
    };
    if settings.notation.show_note_labels
        && let EventKind::Chord(notes) = &e.kind
    {
        let labels = notes
            .iter()
            .map(|n| {
                format!(
                    "{}{}",
                    n.pitch
                        .class
                        .name(settings.notation.naming == Naming::Solfege),
                    match n.pitch.accidental {
                        -2 => "♭♭",
                        -1 => "♭",
                        1 => "♯",
                        2 => "♯♯",
                        _ => "",
                    }
                )
            })
            .collect::<Vec<_>>()
            .join(" · ");
        text += &format!("_\\markup \\tiny {}", quoted(&labels));
    }
    Ok(text)
}
impl Engraver for LilyPond {
    fn source(&self, score: &Score, settings: &Settings) -> Result<String, EngravingError> {
        score
            .validate()
            .map_err(|e| EngravingError::Invalid(e.to_string()))?;
        settings
            .validate()
            .map_err(|e| EngravingError::Invalid(e.to_string()))?;
        let (width, height) = settings.layout.dimensions_mm();
        let margin = settings.layout.margin_mm;
        let mut text = format!(
            "\\version \"2.26.0\"\n\\language \"nederlands\"\n{}\n#(set-global-staff-size {})\n\\header {{ title = {} tagline = ##f }}\n",
            scheme_shapes(settings),
            settings.layout.staff_size(),
            if settings.layout.show_title {
                quoted(&score.title)
            } else {
                "##f".into()
            }
        );
        // Explicit dimensions avoid a PostScript landscape rotation mismatch in some GS builds.
        text += &format!(
            "\\paper {{ paper-width = {width}\\mm paper-height = {height}\\mm landscape = ##f top-margin = {margin}\\mm bottom-margin = {margin}\\mm left-margin = {margin}\\mm right-margin = {margin}\\mm indent = 0\\mm print-page-number = #{} ragged-last-bottom = ##t\n",
            if settings.layout.page_numbers {
                "#t"
            } else {
                "#f"
            }
        );
        if let Some(count) = settings.layout.systems_per_page {
            text += &format!("systems-per-page = {count}\n");
        }
        text += &format!(
            "system-system-spacing.basic-distance = {}\n}}\n",
            settings.layout.staff_spacing + 8.0
        );
        text += "\\score { <<\n";
        for (part_index, part) in score.parts.iter().enumerate() {
            let grand = part.staves.len() > 1;
            if grand {
                text += "\\new PianoStaff <<\n";
            }
            for (staff_index, staff) in part.staves.iter().enumerate() {
                text += &format!(
                    "\\new Staff = \"staff-{part_index}-{staff_index}\" \\with {{ \\override StaffSymbol.thickness = #1.1 \\override TimeSignature.style = #'numbered }} <<\n"
                );
                let voices = staff
                    .measures
                    .first()
                    .map(|m| m.voices.iter().map(|v| v.id).collect::<Vec<_>>())
                    .unwrap_or_default();
                for (voice_index, id) in voices.iter().enumerate() {
                    text += &format!(
                        "\\new Voice = \"voice-{part_index}-{staff_index}-{}\" {{ \\clef {} \\{} \\autoBeamOff\n",
                        id.0,
                        match staff.clef {
                            Clef::Treble => "treble",
                            Clef::Bass => "bass",
                        },
                        if voices.len() == 1 {
                            "oneVoice"
                        } else {
                            match voice_index % 4 {
                                0 => "voiceOne",
                                1 => "voiceTwo",
                                2 => "voiceThree",
                                _ => "voiceFour",
                            }
                        }
                    );
                    if voices.len() == 1 {
                        text += match settings.notation.stem_direction {
                            StemDirection::Auto => "",
                            StemDirection::Up => "\\stemUp\n",
                            StemDirection::Down => "\\stemDown\n",
                        };
                    }
                    if settings.notation.accidentals == AccidentalPolicy::Cautionary {
                        text += "\\accidentalStyle modern-cautionary\n";
                    }
                    let mut previous_time = None;
                    let mut previous_key = None;
                    for measure in &staff.measures {
                        if voice_index == 0 {
                            if previous_time != Some(measure.time) {
                                text += &format!(
                                    "\\time {}/{}\n",
                                    measure.time.numerator, measure.time.denominator
                                );
                                previous_time = Some(measure.time);
                            }
                            if previous_key != Some(measure.key) {
                                text += &format!("{}\n", key_name(measure.key));
                                previous_key = Some(measure.key);
                            }
                            text += &format!(
                                "\\set Timing.measureLength = #(/ {} {})\n",
                                measure.length,
                                TICKS_PER_QUARTER * 4
                            );
                        }
                        let voice =
                            measure.voices.iter().find(|v| v.id == *id).ok_or_else(|| {
                                EngravingError::Invalid(
                                    "Voice structure changes between measures".into(),
                                )
                            })?;
                        let mut i = 0;
                        while i < voice.events.len() {
                            let e = &voice.events[i];
                            if let Some(tuplet) = e.duration.tuplet {
                                let mut j = i + 1;
                                while j < voice.events.len()
                                    && voice.events[j].duration.tuplet == Some(tuplet)
                                    && voice.events[j].offset / 960 == e.offset / 960
                                {
                                    j += 1;
                                }
                                text +=
                                    &format!("\\tuplet {}/{} {{ ", tuplet.actual, tuplet.normal);
                                for event_item in &voice.events[i..j] {
                                    text += &event(event_item, settings)?;
                                    text.push(' ');
                                }
                                text += "} ";
                                i = j;
                            } else {
                                text += &event(e, settings)?;
                                text.push(' ');
                                i += 1;
                            }
                        }
                        text += "|\n";
                        let usable_width = width - 2.0 * margin;
                        let target = match settings.layout.preset {
                            configuration::Preset::Large => 85.0,
                            configuration::Preset::Intermediate => 65.0,
                            configuration::Preset::Compact => 42.0,
                        };
                        let bars_per_system = settings
                            .layout
                            .measures_per_system
                            .map(u32::from)
                            .unwrap_or_else(|| (usable_width / target).floor().max(1.0) as u32);
                        if voice_index == 0 && measure.number.is_multiple_of(bars_per_system) {
                            text += "\\break\n";
                        }
                    }
                    text += "\\bar \"|.\" }\n";
                }
                if settings.notation.show_tempo && part_index == 0 && staff_index == 0 {
                    text += "\\new NullVoice { ";
                    let mut cursor = 0;
                    let end = staff
                        .measures
                        .last()
                        .map(|m| m.start + m.length)
                        .unwrap_or(0);
                    for tempo in &score.tempos {
                        if tempo.tick >= end {
                            break;
                        }
                        if tempo.tick > cursor {
                            text +=
                                &format!("s1*{}/{} ", tempo.tick - cursor, TICKS_PER_QUARTER * 4);
                        }
                        text += &format!(
                            "\\tempo 4 = {} ",
                            (60_000_000.0 / f64::from(tempo.value.max(1))).round() as u32
                        );
                        cursor = tempo.tick;
                    }
                    if cursor < end {
                        text += &format!("s1*{}/{} ", end - cursor, TICKS_PER_QUARTER * 4);
                    }
                    text += "}\n";
                }
                text += ">>\n";
            }
            if grand {
                text += ">>\n";
            }
        }
        let spacing = match settings.layout.preset {
            configuration::Preset::Large => 2.3,
            configuration::Preset::Intermediate => 1.5,
            configuration::Preset::Compact => 1.0,
        };
        let bar_numbers = if settings.layout.show_bar_numbers {
            ""
        } else {
            "\\omit BarNumber "
        };
        text += &format!(
            ">> \\layout {{ \\context {{ \\Score {bar_numbers}\\override SpacingSpanner.common-shortest-duration = #(ly:make-moment 1 8) \\override SpacingSpanner.spacing-increment = #{spacing} }} \\context {{ \\PianoStaff \\override StaffGrouper.staff-staff-spacing.basic-distance = #{} }} }} }}\n",
            settings.layout.staff_spacing
        );
        Ok(text)
    }
    fn render(&self, score: &Score, settings: &Settings) -> Result<RenderedScore, EngravingError> {
        let source = self.source(score, settings)?;
        let temp = tempfile::Builder::new()
            .prefix("solfeggio4kids-")
            .tempdir()?;
        fs::write(temp.path().join("score.ly"), &source)?;
        fs::create_dir_all(temp.path().join("cache"))?;
        let mut log = self.run(temp.path(), false)?;
        log += &self.run(temp.path(), true)?;
        let pdf = read_bounded(&temp.path().join("score.pdf"))?;
        if !pdf.starts_with(b"%PDF-") {
            return Err(EngravingError::Backend("No valid PDF was produced".into()));
        }
        let mut svg_paths: Vec<_> = fs::read_dir(temp.path())?
            .filter_map(Result::ok)
            .map(|e| e.path())
            .filter(|p| p.extension().is_some_and(|s| s == "svg"))
            .collect();
        svg_paths.sort_by_key(|p| {
            p.file_stem()
                .and_then(|s| s.to_str())
                .and_then(|s| s.rsplit('-').next())
                .and_then(|n| n.parse::<u32>().ok())
                .unwrap_or(0)
        });
        let pages = svg_paths
            .iter()
            .map(|p| {
                String::from_utf8(read_bounded(p)?)
                    .map_err(|_| EngravingError::Backend("SVG output was not UTF-8".into()))
            })
            .collect::<Result<Vec<_>, _>>()?;
        if pages.is_empty() {
            return Err(EngravingError::Backend("No SVG pages were produced".into()));
        }
        Ok(RenderedScore {
            pdf,
            pages,
            source,
            log,
        })
    }
}
fn read_bounded(path: &Path) -> Result<Vec<u8>, EngravingError> {
    const MAX: u64 = 64 * 1024 * 1024;
    let file = fs::File::open(path)?;
    if file.metadata()?.len() > MAX {
        return Err(EngravingError::Backend(
            "Rendered output exceeded 64 MiB".into(),
        ));
    }
    let mut bytes = vec![];
    file.take(MAX + 1).read_to_end(&mut bytes)?;
    if bytes.len() as u64 > MAX {
        return Err(EngravingError::Backend(
            "Rendered output exceeded 64 MiB".into(),
        ));
    }
    Ok(bytes)
}
impl LilyPond {
    fn run(&self, dir: &Path, svg: bool) -> Result<String, EngravingError> {
        let log_path = dir.join(if svg { "svg.log" } else { "pdf.log" });
        let log = fs::File::create(&log_path)?;
        let mut command = Command::new(&self.executable);
        command
            .current_dir(dir)
            .env("XDG_CACHE_HOME", dir.join("cache"))
            .env("SOURCE_DATE_EPOCH", "946684800")
            .args([
                "-dno-point-and-click",
                "-dno-strip-output-dir",
                "-o",
                "score",
            ])
            .stdin(Stdio::null())
            .stdout(Stdio::from(log.try_clone()?))
            .stderr(Stdio::from(log));
        if svg {
            command.args(["--svg", "-dbackend=svg"]);
        }
        command.arg("score.ly");
        #[cfg(unix)]
        {
            use std::os::unix::process::CommandExt;
            // Isolated process group lets a timeout also stop Ghostscript/font subprocesses.
            unsafe {
                command.pre_exec(|| {
                    if libc::setsid() < 0 {
                        return Err(std::io::Error::last_os_error());
                    }
                    let cpu = libc::rlimit {
                        rlim_cur: 60,
                        rlim_max: 60,
                    };
                    let memory = libc::rlimit {
                        rlim_cur: 2 * 1024 * 1024 * 1024,
                        rlim_max: 2 * 1024 * 1024 * 1024,
                    };
                    let output = libc::rlimit {
                        rlim_cur: 128 * 1024 * 1024,
                        rlim_max: 128 * 1024 * 1024,
                    };
                    for (resource, limit) in [
                        (libc::RLIMIT_CPU, cpu),
                        (libc::RLIMIT_AS, memory),
                        (libc::RLIMIT_FSIZE, output),
                    ] {
                        if libc::setrlimit(resource, &limit) != 0 {
                            return Err(std::io::Error::last_os_error());
                        }
                    }
                    Ok(())
                });
            }
        }
        let mut child = command
            .spawn()
            .map_err(|e| EngravingError::Missing(e.to_string()))?;
        let start = Instant::now();
        loop {
            if let Some(status) = child.try_wait()? {
                let bytes = read_bounded(&log_path)?;
                let log = String::from_utf8_lossy(&bytes).into_owned();
                if !status.success() {
                    return Err(EngravingError::Backend(
                        log.chars()
                            .rev()
                            .take(6000)
                            .collect::<String>()
                            .chars()
                            .rev()
                            .collect(),
                    ));
                }
                return Ok(log);
            }
            if start.elapsed() > self.timeout {
                #[cfg(unix)]
                unsafe {
                    libc::kill(-(child.id() as i32), libc::SIGKILL);
                }
                let _ = child.kill();
                let _ = child.wait();
                return Err(EngravingError::Timeout(self.timeout.as_secs()));
            }
            thread::sleep(Duration::from_millis(25));
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn metadata_is_only_quoted_text() {
        assert_eq!(
            quoted("x\" \\include \"evil\"\n"),
            "\"x\\\" \\\\include \\\"evil\\\"\""
        );
        assert_eq!(pitch_name(Pitch::from_midi(60, false)), "c'");
    }
}
