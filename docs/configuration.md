# Configuration and profiles

Settings live in `$XDG_CONFIG_HOME/solfeggio4kids/settings.toml`, or `~/.config/solfeggio4kids/settings.toml` when XDG_CONFIG_HOME is absent or relative. Profiles live in the adjacent `profiles/` directory. The GUI and CLI use the same Rust `Settings` representation.

The rename starts with fresh settings. Files from earlier ColourScore installations are left untouched and are not loaded automatically. A previous TOML profile can still be validated and imported explicitly using the commands below.

Generate the full documented schema and defaults:

```sh
solfeggio4kids defaults --output original.toml
solfeggio4kids profiles validate original.toml
solfeggio4kids profiles import original.toml my-piano
solfeggio4kids profiles export my-piano exported.toml
```

`resources/presets/original-piano.toml` contains the seven requested hexadecimal approximations and all nine octave shapes. Factory profiles are `original-piano`, `beginner`, `first-steps` and `compact`. User files may override those names; Restore defaults always constructs independent factory values.

## Large print for first steps

The `first-steps` profile uses 56-point staves, two bars per line, the original colours, upward stems for single-voice staves, a first-page title, and no printed tempo, bar numbers or note labels. Octave 4 uses a horizontal oval without rotation from the profile's reusable custom shapes; other octave assignments retain their factory geometries. Its reference example occupies two A4 landscape pages, four bars per page. See [early-reader layouts](early-readers.md).

`layout.hollow_outline_width` controls half/whole notehead strokes in staff-space units, multiplied by note scale. Valid values are 0.08–0.30; old profiles default to 0.12 and First steps uses 0.24. Filled heads keep their 0.12 edge, and hollow heads have transparent interiors with no white backing, allowing staff and ledger lines to show through. The shape gallery previews the configured outline. This print setting changes appearance only.

In Page layout, adjust `staff_size_pt` (16–72 points; blank uses the selected preset), `measures_per_system` (1–16; automatic when unset), `show_title` and `show_bar_numbers`. Musical notation provides `show_tempo` and `stem_direction` (`auto`, `up`, `down`). A direction preference applies only to single-voice staves; independent polyphonic voices retain their opposing stems. These PDF/SVG presentation options do not alter the score's notes, rhythm or tempo map. MusicXML retains interoperable musical data and may be laid out differently by other applications. Existing schema-1 profiles receive the original automatic layout and visible markings when these additive fields are absent.

## Validation

`schema_version = 1` is required. Version 0 migrates to version 1 and gains an explicit circle fallback. Unknown schema versions, unknown fields, duplicate note aliases, missing pitch colours, invalid RGB values, unknown shapes, missing octaves, out-of-range dimensions and incompatible track selections are errors. Files are limited to 256 KiB. Saving validates first, writes a temporary file in the destination directory, syncs it and renames it atomically. Invalid settings never replace a valid profile.

Colour keys accept `C D E F G A B` or `Do Ré Mi Fa Sol La Si`, including `Re`. Quote accented TOML keys, for example `"Ré" = "#F29135"`. Combining `C` and `Do` is a duplicate even if their colours match. Names are normalized internally and saving writes canonical letters. Naming choices change labels, not pitch data.

Accidentals inherit their spelled letter's colour. An optional `[notes.accidentals]` table accepts canonical keys such as `"C#"`, `"Db"` and `"F##"`. Octaves outside 0–8 use `octaves.fallback`; pitches in a configured octave still use that octave's shape even outside the 88-key range.

## Custom vector shapes

Add `[[custom_shapes]]` entries with `id`, `path` and `stem_y`, then reference the ID in `[octaves.shapes]`. Paths support whitespace-separated absolute M, L, C and Z commands, coordinates within two staff spaces, at most 512 tokens, and a finite stem attachment between −1 and 1. IDs use lowercase letters, digits and underscores. Built-ins cannot be replaced and at most 64 custom shapes are accepted. This restricted SVG path subset excludes scripts, URLs, filters, embedded images and arbitrary Scheme.

## Per-song interpretation

The sidebar's **Score title** field sets a title for the current MIDI file, updates the preview and is saved with that song's options. It prints at the top of the first page only. The CLI equivalent is `--title "Ba ba Black Sheep"`; an explicit CLI title enables title printing. Empty titles fall back to the input filename. Titles accept at most 160 printable characters and are escaped before engraving. The same score title is exported to MusicXML.

The GUI saves track selection and duration/hand/voice corrections in `songs/<fingerprint>.json` below the config directory. The fingerprint uses the canonical source path and MIDI contents; changing a MIDI file does not apply stale IDs to new events. These are local interpretation files, not MIDI modifications.

The CLI accepts `--corrections file.json` with this structure:

```json
{"tracks": [1, 2], "assignments": {"12": {"hand": "left", "voice": 2}}, "durations": {"12": {"value": "half", "dots": 0}}}
```

Omitted/empty tracks means all tracks. IDs and track indices are zero-based; voices are 1–32. A null hand or voice retains automatic inference.

`durations` is optional, so existing correction files remain valid. Values are `whole`, `half`, `quarter`, `eighth` or `sixteenth`; `dots` defaults to zero and accepts 0–2. A duration overrides the complete source note after onset quantization, before voices, ties and measures are reconstructed. It does not move later notes or change pitch spelling. Gaps become rests; overlaps are retained, and incompatible overlaps in a forced manual voice produce an error. Remove an ID from `durations` to restore its automatic length independently of hand/voice corrections.

`--song-overrides song.toml` merges a partial TOML table into the selected profile before full validation, for example `[layout]` with `preset = "large"`. CLI overrides such as `--mode grand` are applied last. The GUI retains global visual settings separately from per-song hand/voice corrections. Recent paths stay local; clear the settings file's `recent_files` array to remove the list.
