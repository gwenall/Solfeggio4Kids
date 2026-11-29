//! Educational appearance only; changing a style cannot mutate a score.
use music_core::{Pitch, PitchClass};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use thiserror::Error;

#[derive(Debug, Error)]
#[error("{0}")]
pub struct StyleError(pub String);
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(transparent)]
pub struct ShapeId(pub String);
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Shape {
    pub id: ShapeId,
    /// Restricted SVG grammar: absolute M, L, C and Z commands, in staff spaces, y up.
    pub path: String,
    pub stem_y: f32,
}
impl Shape {
    pub fn validate(&self) -> Result<(), StyleError> {
        if self.id.0.is_empty()
            || self.id.0.len() > 48
            || !self
                .id
                .0
                .bytes()
                .all(|b| b.is_ascii_lowercase() || b == b'_' || b.is_ascii_digit())
        {
            return Err(StyleError(
                "Shape identifiers need lowercase letters, digits or underscores (1–48 characters)"
                    .into(),
            ));
        }
        if !self.stem_y.is_finite() || self.stem_y.abs() > 1.0 {
            return Err(StyleError(
                "Stem attachment must be between −1 and 1".into(),
            ));
        }
        let tokens: Vec<_> = self.path.split_whitespace().collect();
        if tokens.len() > 512 || tokens.first() != Some(&"M") {
            return Err(StyleError(
                "Shape path must begin with M and contain at most 512 tokens".into(),
            ));
        }
        let mut i = 0;
        while i < tokens.len() {
            let count = match tokens[i] {
                "M" | "L" => 2,
                "C" => 6,
                "Z" => 0,
                _ => {
                    return Err(StyleError(
                        "Shape path only supports absolute M, L, C, Z commands".into(),
                    ));
                }
            };
            if i + count >= tokens.len() {
                return Err(StyleError("Incomplete shape path command".into()));
            }
            for token in &tokens[i + 1..i + 1 + count] {
                let n = token
                    .parse::<f32>()
                    .map_err(|_| StyleError("Shape coordinates must be numbers".into()))?;
                if !n.is_finite() || n.abs() > 2.0 {
                    return Err(StyleError(
                        "Shape coordinates must be finite and within two staff spaces".into(),
                    ));
                }
            }
            i += count + 1;
        }
        Ok(())
    }
}
pub fn builtin_shapes() -> Vec<Shape> {
    let paths = [
        // Octave 0: the slanted hexagon of the reference keyboard stickers (A0, B0).
        (
            "hexagon",
            "M 0.39 0.68 L 0.46 0.2 L 0.06 -0.5 L -0.39 -0.68 L -0.46 -0.2 L -0.06 0.5 Z",
            0.0,
        ),
        (
            "semicircle_down",
            "M -0.65 0.4 L 0.65 0.4 C 0.65 -0.8 -0.65 -0.8 -0.65 0.4 Z",
            0.65,
        ),
        (
            "double_triangle_down",
            "M -0.6 0.55 L 0.6 0.55 L 0.32 0.2 L 0.6 0.2 L 0 -0.55 L -0.6 0.2 L -0.32 0.2 Z",
            0.8,
        ),
        ("triangle_down", "M -0.65 0.45 L 0.65 0.45 L 0 -0.55 Z", 0.8),
        (
            "circle",
            "M 0.55 0 C 0.55 0.304 0.304 0.55 0 0.55 C -0.304 0.55 -0.55 0.304 -0.55 0 C -0.55 -0.304 -0.304 -0.55 0 -0.55 C 0.304 -0.55 0.55 -0.304 0.55 0 Z",
            0.0,
        ),
        (
            "square",
            "M -0.52 -0.5 L 0.52 -0.5 L 0.52 0.5 L -0.52 0.5 Z",
            0.0,
        ),
        ("triangle_up", "M -0.65 -0.45 L 0.65 -0.45 L 0 0.55 Z", -0.8),
        (
            "double_triangle_up",
            "M -0.6 -0.55 L 0.6 -0.55 L 0.32 -0.2 L 0.6 -0.2 L 0 0.55 L -0.6 -0.2 L -0.32 -0.2 Z",
            -0.8,
        ),
        (
            "semicircle_up",
            "M -0.65 -0.4 L 0.65 -0.4 C 0.65 0.8 -0.65 0.8 -0.65 -0.4 Z",
            -0.65,
        ),
        // Former octave-0 shape, kept so saved profiles that name it stay valid.
        (
            "oval",
            "M -0.85 0 C -0.85 0.55 0.85 0.55 0.85 0 C 0.85 -0.55 -0.85 -0.55 -0.85 0 Z",
            0.0,
        ),
    ];
    paths
        .into_iter()
        .map(|(id, path, stem_y)| Shape {
            id: ShapeId(id.into()),
            path: path.into(),
            stem_y,
        })
        .collect()
}
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NoteColors {
    #[serde(deserialize_with = "deserialize_palette")]
    pub colors: BTreeMap<PitchClass, String>,
    #[serde(default)]
    pub accidentals: BTreeMap<String, String>,
}
fn deserialize_palette<'de, D: serde::Deserializer<'de>>(
    d: D,
) -> Result<BTreeMap<PitchClass, String>, D::Error> {
    struct PaletteVisitor;
    impl<'de> serde::de::Visitor<'de> for PaletteVisitor {
        type Value = BTreeMap<PitchClass, String>;
        fn expecting(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
            f.write_str("seven unique letter or fixed-do colour entries")
        }
        fn visit_map<M: serde::de::MapAccess<'de>>(
            self,
            mut m: M,
        ) -> Result<Self::Value, M::Error> {
            let mut palette = BTreeMap::new();
            while let Some((alias, color)) = m.next_entry::<String, String>()? {
                let pitch = PitchClass::alias(&alias).map_err(serde::de::Error::custom)?;
                if palette.insert(pitch, color).is_some() {
                    return Err(serde::de::Error::custom(format!(
                        "Duplicate aliases for {pitch}"
                    )));
                }
            }
            Ok(palette)
        }
    }
    d.deserialize_map(PaletteVisitor)
}
impl Default for NoteColors {
    fn default() -> Self {
        Self {
            colors: PitchClass::ALL
                .into_iter()
                .zip(
                    [
                        "#E94B4B", "#F29135", "#F2D235", "#5D3B28", "#307E66", "#46388A", "#387BD0",
                    ]
                    .map(String::from),
                )
                .collect(),
            accidentals: BTreeMap::new(),
        }
    }
}
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct OctaveShapes {
    pub shapes: BTreeMap<String, ShapeId>,
    #[serde(default = "fallback_shape")]
    pub fallback: ShapeId,
}
fn fallback_shape() -> ShapeId {
    ShapeId("circle".into())
}
impl Default for OctaveShapes {
    fn default() -> Self {
        Self {
            shapes: builtin_shapes()
                .into_iter()
                .take(9)
                .enumerate()
                .map(|(i, s)| (i.to_string(), s.id))
                .collect(),
            fallback: ShapeId("circle".into()),
        }
    }
}
pub fn validate_color(color: &str) -> Result<(), StyleError> {
    if color.len() != 7
        || !color.starts_with('#')
        || !color[1..].bytes().all(|b| b.is_ascii_hexdigit())
    {
        return Err(StyleError(format!("Invalid colour {color:?}; use #RRGGBB")));
    }
    Ok(())
}
pub fn rgb(color: &str) -> Result<[f32; 3], StyleError> {
    validate_color(color)?;
    let n =
        u32::from_str_radix(&color[1..], 16).map_err(|_| StyleError("Invalid RGB value".into()))?;
    Ok([
        ((n >> 16) & 255) as f32 / 255.0,
        ((n >> 8) & 255) as f32 / 255.0,
        (n & 255) as f32 / 255.0,
    ])
}
impl NoteColors {
    pub fn color(&self, pitch: Pitch) -> &str {
        let alias = format!(
            "{}{}",
            pitch.class,
            match pitch.accidental {
                -2 => "bb",
                -1 => "b",
                1 => "#",
                2 => "##",
                _ => "",
            }
        );
        self.accidentals
            .get(&alias)
            .or_else(|| self.colors.get(&pitch.class))
            .map(String::as_str)
            .unwrap_or("#000000")
    }
    pub fn validate(&self) -> Result<(), StyleError> {
        if self.colors.len() != 7 {
            return Err(StyleError(
                "Provide exactly seven note colours (C/Do through B/Si)".into(),
            ));
        }
        for color in self.colors.values().chain(self.accidentals.values()) {
            validate_color(color)?;
        }
        for alias in self.accidentals.keys() {
            if !PitchClass::ALL.iter().any(|p| {
                ["#", "##", "b", "bb"]
                    .iter()
                    .any(|s| alias == &format!("{p}{s}"))
            }) {
                return Err(StyleError(format!(
                    "Invalid accidental colour alias: {alias}"
                )));
            }
        }
        Ok(())
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn every_octave_mapping_is_distinct_and_pitch_independent() {
        let shapes = OctaveShapes::default();
        let colors = NoteColors::default();
        assert_eq!(shapes.shapes.len(), 9);
        for (octave, id) in &shapes.shapes {
            assert_eq!(id, &builtin_shapes()[octave.parse::<usize>().unwrap()].id);
            for class in PitchClass::ALL {
                assert_eq!(
                    colors.color(Pitch {
                        class,
                        accidental: 0,
                        octave: octave.parse().unwrap()
                    }),
                    colors.colors[&class]
                );
            }
        }
        assert_eq!(shapes.shapes["0"].0, "hexagon");
        assert_eq!(shapes.shapes["2"].0, "double_triangle_down");
        assert_eq!(shapes.shapes["7"].0, "double_triangle_up");
        for shape in builtin_shapes() {
            shape.validate().unwrap();
        }
    }
    #[test]
    fn palette_follows_the_reference_drawing_and_keyboard() {
        let colors = NoteColors::default();
        let expected = [
            "#E94B4B", "#F29135", "#F2D235", "#5D3B28", "#307E66", "#46388A", "#387BD0",
        ];
        for (class, hex) in PitchClass::ALL.into_iter().zip(expected) {
            assert_eq!(colors.colors[&class], hex);
        }
        // A (dark indigo-violet) must stay clearly darker than B (blue).
        let lum = |c: &str| {
            let [r, g, b] = rgb(c).unwrap();
            0.2126 * r + 0.7152 * g + 0.0722 * b
        };
        assert!(lum(expected[5]) + 0.15 < lum(expected[6]));
    }
    #[test]
    fn reject_code_injection_and_invalid_colours() {
        let mut shape = builtin_shapes().remove(0);
        shape.path = "M 0 0 #(system evil)".into();
        assert!(shape.validate().is_err());
        assert!(validate_color("red").is_err());
        assert!(validate_color("#GG0000").is_err());
    }
}
