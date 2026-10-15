//! Versioned, strictly validated user profiles. Factory defaults never depend on user files.
use notation_style::{NoteColors, OctaveShapes, Shape, builtin_shapes};
use serde::{Deserialize, Serialize};
use std::{
    collections::BTreeMap,
    fs,
    io::{Read, Write},
    path::{Path, PathBuf},
};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum ConfigError {
    #[error("Configuration: {0}")]
    Invalid(String),
    #[error("Could not read or save configuration: {0}")]
    Io(#[from] std::io::Error),
    #[error("Invalid TOML: {0}")]
    Parse(#[from] toml::de::Error),
    #[error("Could not encode configuration: {0}")]
    Encode(#[from] toml::ser::Error),
}
macro_rules! choice {
    ($name:ident { $($item:ident => $value:literal),+ }) => {
        #[derive(Debug,Clone,Copy,PartialEq,Eq,Serialize,Deserialize)]
        pub enum $name { $(#[serde(rename=$value)] $item),+ }
    }
}
choice!(Naming { Solfege=>"solfege", Letters=>"letters" });
choice!(ScoreMode { Auto=>"auto", Single=>"single", Grand=>"grand" });
choice!(Preset { Large=>"large", Intermediate=>"intermediate", Compact=>"compact" });
choice!(Paper { A4=>"A4", A3=>"A3", Letter=>"Letter", Custom=>"custom" });
choice!(Orientation { Portrait=>"portrait", Landscape=>"landscape" });
choice!(Quantization { Auto=>"auto", Quarter=>"quarter", Eighth=>"eighth", Sixteenth=>"sixteenth", ThirtySecond=>"thirty_second", Triplet=>"triplet" });
choice!(HandAssignment { Auto=>"auto", Tracks=>"tracks", Heuristic=>"heuristic" });
choice!(AccidentalPolicy { Standard=>"standard", Cautionary=>"cautionary" });
choice!(StemDirection { Auto=>"auto", Up=>"up", Down=>"down" });
choice!(OutputFormat { Pdf=>"pdf", Svg=>"svg", Musicxml=>"musicxml" });

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Notation {
    pub naming: Naming,
    pub show_note_labels: bool,
    pub show_tempo: bool,
    /// Applied only to staves with a single voice; polyphony retains voice directions.
    pub stem_direction: StemDirection,
    pub score_mode: ScoreMode,
    pub single_clef: music_core_clef::ClefChoice,
    pub accidentals: AccidentalPolicy,
    pub key_override: Option<i8>,
}
// Keep configuration's serialized choices independent of score implementation.
pub mod music_core_clef {
    use serde::{Deserialize, Serialize};
    #[derive(Debug, Clone, Copy, Serialize, Deserialize)]
    #[serde(rename_all = "snake_case")]
    pub enum ClefChoice {
        Treble,
        Bass,
    }
}
impl Default for Notation {
    fn default() -> Self {
        Self {
            naming: Naming::Solfege,
            show_note_labels: false,
            show_tempo: true,
            stem_direction: StemDirection::Auto,
            score_mode: ScoreMode::Auto,
            single_clef: music_core_clef::ClefChoice::Treble,
            accidentals: AccidentalPolicy::Standard,
            key_override: None,
        }
    }
}
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Layout {
    pub paper: Paper,
    pub orientation: Orientation,
    pub preset: Preset,
    pub margin_mm: f64,
    pub width_mm: f64,
    pub height_mm: f64,
    pub staff_spacing: f64,
    pub note_scale: f64,
    /// Stroke width in staff spaces; only hollow noteheads use this width.
    pub hollow_outline_width: f64,
    pub staff_size_pt: Option<f64>,
    pub measures_per_system: Option<u8>,
    pub systems_per_page: Option<u8>,
    pub page_numbers: bool,
    pub show_title: bool,
    pub show_bar_numbers: bool,
}
impl Default for Layout {
    fn default() -> Self {
        Self {
            paper: Paper::A4,
            orientation: Orientation::Landscape,
            preset: Preset::Intermediate,
            margin_mm: 8.0,
            width_mm: 210.0,
            height_mm: 297.0,
            staff_spacing: 12.0,
            note_scale: 1.0,
            hollow_outline_width: 0.12,
            staff_size_pt: None,
            measures_per_system: None,
            systems_per_page: None,
            page_numbers: true,
            show_title: true,
            show_bar_numbers: true,
        }
    }
}
impl Layout {
    pub fn dimensions_mm(&self) -> (f64, f64) {
        let (w, h) = match self.paper {
            Paper::A4 => (210.0, 297.0),
            Paper::A3 => (297.0, 420.0),
            Paper::Letter => (215.9, 279.4),
            Paper::Custom => (self.width_mm, self.height_mm),
        };
        match self.orientation {
            Orientation::Portrait => (w.min(h), w.max(h)),
            Orientation::Landscape => (w.max(h), w.min(h)),
        }
    }
    pub fn staff_size(&self) -> f64 {
        self.staff_size_pt.unwrap_or(match self.preset {
            Preset::Large => 32.0,
            Preset::Intermediate => 24.0,
            Preset::Compact => 18.0,
        })
    }
}
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Transcription {
    pub quantization: Quantization,
    pub strength: f64,
    pub hand_assignment: HandAssignment,
    pub split_midi_note: u8,
    pub left_track: Option<u16>,
    pub right_track: Option<u16>,
    pub use_sustain: bool,
}
impl Default for Transcription {
    fn default() -> Self {
        Self {
            quantization: Quantization::Auto,
            strength: 1.0,
            hand_assignment: HandAssignment::Auto,
            split_midi_note: 60,
            left_track: None,
            right_track: None,
            use_sustain: false,
        }
    }
}
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Export {
    pub format: OutputFormat,
    pub vector_output: bool,
}
impl Default for Export {
    fn default() -> Self {
        Self {
            format: OutputFormat::Pdf,
            vector_output: true,
        }
    }
}
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Settings {
    pub schema_version: u32,
    pub profile: String,
    pub notation: Notation,
    pub notes: NoteColors,
    pub octaves: OctaveShapes,
    pub layout: Layout,
    pub transcription: Transcription,
    pub export: Export,
    pub custom_shapes: Vec<Shape>,
    pub recent_files: Vec<PathBuf>,
}
impl Default for Settings {
    fn default() -> Self {
        Self {
            schema_version: 1,
            profile: "Original Piano".into(),
            notation: Notation::default(),
            notes: NoteColors::default(),
            octaves: OctaveShapes::default(),
            layout: Layout::default(),
            transcription: Transcription::default(),
            export: Export::default(),
            custom_shapes: vec![],
            recent_files: vec![],
        }
    }
}
impl Settings {
    pub fn validate(&self) -> Result<(), ConfigError> {
        let invalid = |s: &str| ConfigError::Invalid(s.into());
        if self.schema_version != 1 {
            return Err(invalid("Unsupported schema_version; expected 1"));
        }
        if self.profile.trim().is_empty()
            || self.profile.len() > 120
            || self.profile.chars().any(char::is_control)
        {
            return Err(invalid(
                "Profile name must contain 1–120 printable characters",
            ));
        }
        self.notes.validate().map_err(|e| invalid(&e.to_string()))?;
        let mut registry: BTreeMap<_, _> = builtin_shapes()
            .into_iter()
            .map(|s| (s.id.clone(), s))
            .collect();
        if self.custom_shapes.len() > 64 {
            return Err(invalid("At most 64 custom shapes are allowed"));
        }
        for shape in &self.custom_shapes {
            shape.validate().map_err(|e| invalid(&e.to_string()))?;
            if registry.insert(shape.id.clone(), shape.clone()).is_some() {
                return Err(invalid(
                    "Custom shape identifiers must be unique and cannot replace built-ins",
                ));
            }
        }
        if self.octaves.shapes.len() != 9
            || !(0..=8).all(|o| self.octaves.shapes.contains_key(&o.to_string()))
        {
            return Err(invalid("Configure all nine octaves, 0 through 8"));
        }
        for id in self
            .octaves
            .shapes
            .values()
            .chain(std::iter::once(&self.octaves.fallback))
        {
            if !registry.contains_key(id) {
                return Err(invalid(&format!("Unknown shape: {}", id.0)));
            }
        }
        let l = &self.layout;
        let (w, h) = l.dimensions_mm();
        for (label, v, min, max) in [
            ("page width", l.width_mm, 80.0, 2000.0),
            ("page height", l.height_mm, 80.0, 2000.0),
            ("margin", l.margin_mm, 0.0, 100.0),
            ("staff spacing", l.staff_spacing, 6.0, 40.0),
            ("note scale", l.note_scale, 0.7, 1.6),
            (
                "hollow notehead outline",
                l.hollow_outline_width,
                0.08,
                0.30,
            ),
            (
                "quantization strength",
                self.transcription.strength,
                0.0,
                1.0,
            ),
        ] {
            if !v.is_finite() || v < min || v > max {
                return Err(invalid(&format!("{label} must be between {min} and {max}")));
            }
        }
        if 2.0 * l.margin_mm + 60.0 >= w.min(h) {
            return Err(invalid("Margins leave too little space for the score"));
        }
        if l.systems_per_page.is_some_and(|n| n == 0 || n > 12) {
            return Err(invalid("Systems per page must be 1–12"));
        }
        if l.staff_size_pt
            .is_some_and(|n| !n.is_finite() || !(16.0..=72.0).contains(&n))
        {
            return Err(invalid("Staff size must be between 16 and 72 points"));
        }
        if l.measures_per_system.is_some_and(|n| n == 0 || n > 16) {
            return Err(invalid("Measures per system must be 1–16"));
        }
        if self
            .notation
            .key_override
            .is_some_and(|k| !(-7..=7).contains(&k))
        {
            return Err(invalid("Key override must be −7 to 7 fifths"));
        }
        if self.transcription.split_midi_note > 127 {
            return Err(invalid("Hand split must be a MIDI pitch (0–127)"));
        }
        if self.transcription.left_track.is_some()
            && self.transcription.left_track == self.transcription.right_track
        {
            return Err(invalid(
                "Left and right hands must use different explicit tracks",
            ));
        }
        if !self.export.vector_output {
            return Err(invalid(
                "Raster notation output is not supported; vector_output must be true",
            ));
        }
        if self.recent_files.len() > 20 {
            return Err(invalid("At most 20 recent files can be saved"));
        }
        Ok(())
    }
    pub fn shapes(&self) -> Vec<Shape> {
        builtin_shapes()
            .into_iter()
            .chain(self.custom_shapes.clone())
            .collect()
    }
    pub fn shape(&self, octave: i8) -> Shape {
        let id = self
            .octaves
            .shapes
            .get(&octave.to_string())
            .unwrap_or(&self.octaves.fallback);
        self.shapes()
            .into_iter()
            .find(|s| &s.id == id)
            .unwrap_or_else(|| builtin_shapes()[4].clone())
    }
    pub fn parse(text: &str) -> Result<Self, ConfigError> {
        if text.len() > 256 * 1024 {
            return Err(ConfigError::Invalid("Profile exceeds 256 KiB".into()));
        }
        let mut value: toml::Value = toml::from_str(text)?;
        let version = value
            .get("schema_version")
            .and_then(toml::Value::as_integer)
            .ok_or_else(|| ConfigError::Invalid("Missing integer schema_version".into()))?;
        // Version 0 used the same fields without an explicit fallback shape.
        if version == 0 {
            let table = value
                .as_table_mut()
                .ok_or_else(|| ConfigError::Invalid("Expected a TOML table".into()))?;
            table.insert("schema_version".into(), toml::Value::Integer(1));
            if let Some(o) = table.get_mut("octaves").and_then(toml::Value::as_table_mut) {
                o.entry("fallback")
                    .or_insert(toml::Value::String("circle".into()));
            }
        } else if version != 1 {
            return Err(ConfigError::Invalid(format!(
                "Unsupported schema_version {version}; this application supports 0–1"
            )));
        }
        // Deserialize the original text for v1: preserve duplicate alias detection in map visitors.
        let result: Self = if version == 1 {
            toml::from_str(text)?
        } else {
            value.try_into()?
        };
        result.validate()?;
        Ok(result)
    }
    pub fn load(path: &Path) -> Result<Self, ConfigError> {
        Self::parse(&read_bounded(path)?)
    }
    pub fn to_toml(&self) -> Result<String, ConfigError> {
        self.validate()?;
        Ok(toml::to_string_pretty(self)?)
    }
    pub fn save(&self, path: &Path) -> Result<(), ConfigError> {
        let text = self.to_toml()?;
        let parent = path
            .parent()
            .filter(|p| !p.as_os_str().is_empty())
            .unwrap_or(Path::new("."));
        fs::create_dir_all(parent)?;
        let mut temp = tempfile::NamedTempFile::new_in(parent)?;
        temp.write_all(text.as_bytes())?;
        temp.as_file().sync_all()?;
        temp.persist(path).map_err(|e| e.error)?;
        #[cfg(unix)]
        fs::File::open(parent)?.sync_all()?;
        Ok(())
    }
    /// Per-song overrides are the same validated schema, avoiding a second configuration language.
    pub fn with_song_override(&self, path: &Path) -> Result<Self, ConfigError> {
        let mut base: toml::Value = toml::from_str(&self.to_toml()?)?;
        let text = read_bounded(path)?;
        if text.len() > 256 * 1024 {
            return Err(ConfigError::Invalid("Song override exceeds 256 KiB".into()));
        }
        let patch: toml::Value = toml::from_str(&text)?;
        fn merge(base: &mut toml::Value, patch: toml::Value) {
            if let (Some(a), Some(b)) = (base.as_table_mut(), patch.as_table()) {
                for (key, value) in b {
                    if let Some(current) = a.get_mut(key) {
                        merge(current, value.clone());
                    } else {
                        a.insert(key.clone(), value.clone());
                    }
                }
            } else {
                *base = patch;
            }
        }
        merge(&mut base, patch);
        Self::parse(&toml::to_string(&base)?)
    }
}
fn read_bounded(path: &Path) -> Result<String, ConfigError> {
    let file = fs::File::open(path)?;
    let meta = file.metadata()?;
    if !meta.is_file() || meta.len() > 256 * 1024 {
        return Err(ConfigError::Invalid(
            "Choose a regular TOML file no larger than 256 KiB".into(),
        ));
    }
    let mut text = String::new();
    file.take(256 * 1024 + 1).read_to_string(&mut text)?;
    if text.len() > 256 * 1024 {
        return Err(ConfigError::Invalid("Profile exceeds 256 KiB".into()));
    }
    Ok(text)
}
pub fn config_dir() -> Result<PathBuf, ConfigError> {
    if let Some(dir) = std::env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .filter(|p| p.is_absolute())
    {
        return Ok(dir.join("solfeggio4kids"));
    }
    std::env::var_os("HOME")
        .map(|home| PathBuf::from(home).join(".config/solfeggio4kids"))
        .ok_or_else(|| {
            ConfigError::Invalid("Neither HOME nor an absolute XDG_CONFIG_HOME is set".into())
        })
}
pub fn settings_path() -> Result<PathBuf, ConfigError> {
    Ok(config_dir()?.join("settings.toml"))
}
pub fn user_settings() -> Result<Settings, ConfigError> {
    let path = settings_path()?;
    if path.exists() {
        Settings::load(&path)
    } else {
        Ok(Settings::default())
    }
}
pub fn profile_path(name: &str) -> Result<PathBuf, ConfigError> {
    if name.is_empty()
        || name.len() > 80
        || !name
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
    {
        return Err(ConfigError::Invalid(
            "Profile filename needs letters, digits, hyphens or underscores".into(),
        ));
    }
    Ok(config_dir()?.join("profiles").join(format!("{name}.toml")))
}
pub fn load_profile(name: &str) -> Result<Settings, ConfigError> {
    let path = profile_path(name)?;
    if path.exists() {
        return Settings::load(&path);
    }
    match name {
        "original-piano" => Ok(Settings::default()),
        "beginner" => {
            let mut s = Settings {
                profile: "Beginner".into(),
                ..Settings::default()
            };
            s.layout.preset = Preset::Large;
            s.notation.show_note_labels = true;
            Ok(s)
        }
        "first-steps" => {
            let mut s = Settings {
                profile: "First steps".into(),
                ..Settings::default()
            };
            s.layout.preset = Preset::Large;
            s.layout.staff_size_pt = Some(56.0);
            s.layout.measures_per_system = Some(2);
            s.layout.margin_mm = 12.0;
            s.layout.show_title = true;
            s.layout.show_bar_numbers = false;
            s.layout.page_numbers = false;
            s.layout.hollow_outline_width = 0.24;
            // An axis-aligned SVG ellipse: horizontal major axis, with no rotation.
            // Keep the original circle and the nine factory octave geometries intact.
            let oval = Shape {
                id: notation_style::ShapeId("horizontal_oval".into()),
                path: "M 0.56 0 C 0.56 0.22091 0.30928 0.40 0 0.40 C -0.30928 0.40 -0.56 0.22091 -0.56 0 C -0.56 -0.22091 -0.30928 -0.40 0 -0.40 C 0.30928 -0.40 0.56 -0.22091 0.56 0 Z".into(),
                stem_y: 0.0,
            };
            s.octaves.shapes.insert("4".into(), oval.id.clone());
            s.custom_shapes.push(oval);
            s.notation.show_tempo = false;
            s.notation.stem_direction = StemDirection::Up;
            Ok(s)
        }
        "compact" => {
            let mut s = Settings {
                profile: "Compact".into(),
                ..Settings::default()
            };
            s.layout.preset = Preset::Compact;
            Ok(s)
        }
        _ => Err(ConfigError::Invalid(format!(
            "Profile {name:?} was not found"
        ))),
    }
}
pub fn list_profiles() -> Result<Vec<String>, ConfigError> {
    let mut names = vec![
        "original-piano".into(),
        "beginner".into(),
        "first-steps".into(),
        "compact".into(),
    ];
    let dir = config_dir()?.join("profiles");
    if dir.exists() {
        for entry in fs::read_dir(dir)? {
            let p = entry?.path();
            if p.extension().is_some_and(|e| e == "toml")
                && let Some(n) = p.file_stem().and_then(|n| n.to_str())
            {
                names.push(n.into());
            }
        }
    }
    names.sort();
    names.dedup();
    Ok(names)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn roundtrip_atomic_save_and_reject_invalid() {
        let d = tempfile::tempdir().unwrap();
        let p = d.path().join("settings.toml");
        Settings::default().save(&p).unwrap();
        let mut s = Settings::load(&p).unwrap();
        assert_eq!(s.shape(5).id.0, "square");
        s.layout.margin_mm = 200.0;
        assert!(s.save(&p).is_err());
        assert_eq!(Settings::load(&p).unwrap().layout.margin_mm, 8.0);
    }
    #[test]
    fn aliases_conflicts_and_schema() {
        let text = Settings::default().to_toml().unwrap();
        assert!(Settings::parse(&text.replace("C =", "Do =").replace("D =", "\"Ré\" =")).is_ok());
        assert!(
            Settings::parse(&text.replace("C = \"#E94B4B\"", "C = \"#E94B4B\"\nDo = \"#FFFFFF\""))
                .is_err()
        );
        assert!(
            Settings::parse(&text.replace("schema_version = 1", "schema_version = 99")).is_err()
        );
        assert_eq!(
            Settings::parse(&text.replace("schema_version = 1", "schema_version = 0"))
                .unwrap()
                .schema_version,
            1
        );
        assert!(Settings::parse(&(text + "\n[unknown]\nevil = true\n")).is_err());
    }
    #[test]
    fn enlarged_print_settings_roundtrip_and_reject_invalid_sizes() {
        let mut settings = Settings::default();
        settings.layout.staff_size_pt = Some(56.0);
        settings.layout.measures_per_system = Some(2);
        settings.notation.show_tempo = false;
        let loaded = Settings::parse(&settings.to_toml().unwrap()).unwrap();
        assert_eq!(loaded.layout.staff_size(), 56.0);
        assert_eq!(loaded.layout.measures_per_system, Some(2));
        assert!(!loaded.notation.show_tempo);
        for size in [f64::NAN, f64::INFINITY, 0.0, 73.0] {
            settings.layout.staff_size_pt = Some(size);
            assert!(settings.validate().is_err());
        }
        settings.layout.staff_size_pt = Some(56.0);
        for count in [0, 17] {
            settings.layout.measures_per_system = Some(count);
            assert!(settings.validate().is_err());
        }
        settings.layout.measures_per_system = Some(2);
        for width in [f64::NAN, 0.01, 0.5] {
            settings.layout.hollow_outline_width = width;
            assert!(settings.validate().is_err());
        }
        let loaded = Settings::parse("schema_version = 1\nprofile = 'Old profile'\n").unwrap();
        assert!(loaded.notation.show_tempo && loaded.layout.show_title);
        assert!(loaded.layout.staff_size_pt.is_none());
    }
}
