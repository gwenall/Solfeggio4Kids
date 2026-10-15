# Solfeggio4Kids

**Turn music into something a child can see, follow, and play.**

Solfeggio4Kids is an offline, open-source music notation toolkit for families and teachers. Pitch colours help identify notes; nine octave shapes help find their place on the keyboard. Familiar staves, stems, beams, rests, and durations keep the music readable as children progress.

One repository, three ways to work:

| Tool | Use it for |
| --- | --- |
| **CLI** | Convert MIDI and MusicXML, automate exports, and manage notation profiles. |
| **Desktop app** | Open MIDI, preview the score, choose colours and shapes, correct hand assignments, and print. Built with Tauri 2 and Svelte. |
| **MuseScore plugin** | Send written notation from MuseScore Studio 4.x through the same styling and PDF/SVG engine. |

The Rust libraries own the musical logic. The interfaces share the score model, profiles, shape registry, and LilyPond engraving backend.

## Made for learning

- **Seven configurable colours:** Do/C red, Ré/D orange, Mi/E yellow, Fa/F brown, Sol/G green, La/A purple, Si/B blue. Accidentals inherit their spelled note's colour.
- **Nine octave shapes:** vector noteheads from octave 0 through 8, including both double-triangle geometries. Middle C is C4, MIDI 60.
- **Melodies and complete piano scores:** single staff, linked treble/bass staves, chords, independent voices, and hand corrections.
- **Print that stays sharp:** vector PDF and SVG, multipage layouts, A4/A3/Letter/custom sizes, and large educational, intermediate, and compact presets.
- **Friendly first steps:** horizontal oval heads, bold transparent outlines for half/whole notes, explicit time signatures, and a title on the first page.
- **Your music stays local:** no accounts, telemetry, cloud conversion, or runtime network dependency.

## Get started

Use **Rust 1.90+**, **LilyPond 2.26+**, and **Node.js 22.12+ or 24+** for the desktop frontend. The CLI does not need GTK or WebKitGTK. Install LilyPond from its [official distribution](https://lilypond.org/download.html) and put `lilypond` on `PATH`, or set `SOLFEGGIO4KIDS_LILYPOND` to its executable path.

### Command line

```sh
cargo install --locked --path crates/cli
solfeggio4kids doctor

solfeggio4kids convert song.mid --profile first-steps \
  --title "Baa Baa Black Sheep" --output song.pdf --also-svg

solfeggio4kids convert piano.mid --mode grand --paper A4 --output piano.pdf
solfeggio4kids convert score.musicxml --profile original-piano --output score.pdf
solfeggio4kids profiles list
```

The output extension selects PDF, SVG, MusicXML, LilyPond source (`.ly`), or a score report (`.json`). `--also-svg` writes matching preview pages alongside a PDF. `--report score.json` retains the musical structure and conversion diagnostics. Run `solfeggio4kids convert --help` for all options.

MIDI describes a performance: spelling, rhythms, voices, and hands may need interpretation. MusicXML describes written notation and takes a direct import path, preserving supported notation instead of re-quantizing it. Unsupported constructs produce explicit errors; see the [MuseScore integration guide](plugins/musescore/README.md) for its supported scope.

### Desktop

Install the [Linux native prerequisites](docs/linux-build.md), then run:

```sh
cd desktop
npm ci
npm run tauri dev
```

For a packaged build, use `npm run tauri build`. LilyPond remains a separate local dependency. Linux is the primary platform; Windows/macOS packages and clean-machine installation still need release testing.

Open a MIDI file, choose a notation profile, and preview the result. Settings provide colour pickers, an octave-shape gallery, fixed-do/letter naming, and page layout controls. Selecting a note opens hand and voice corrections. PDF export uses the same rendered score as the preview.

### MuseScore Studio

The plugin targets **MuseScore Studio 4.4+** and calls the installed `solfeggio4kids` executable. It exports the open score as uncompressed MusicXML, imports that notation into the Rust score model, and uses the shared engraver to generate coloured PDF/SVG.

Follow [plugin installation and setup](plugins/musescore/README.md). MuseScore is not required for the CLI or desktop app. The real plugin API and export path passed in MuseScore Studio 4.7.5 using a headless harness; an interactive dialog click-through remains to be checked.

## Profiles and examples

Settings live in `~/.config/solfeggio4kids/settings.toml`, or under `$XDG_CONFIG_HOME/solfeggio4kids/`. Profiles are readable TOML files. The rename starts with fresh settings; earlier ColourScore files are left untouched. Profiles can be validated and imported explicitly.

```sh
solfeggio4kids profiles validate custom.toml
solfeggio4kids profiles import custom.toml my-piano
python3 scripts/generate-fixtures.py
cargo build --locked -p solfeggio4kids-cli
python3 scripts/render-examples.py
```

Try the [Baa Baa Black Sheep large-print PDF](tests/artifacts/baa-baa-black-sheep-first-steps.pdf), [two-hand piano example](tests/artifacts/two-hand-piano.pdf), or [nine-shape engraving study](tests/artifacts/engraving-study.pdf). Matching SVGs, score reports, and MusicXML exports are in [tests/artifacts](tests/artifacts/README.md).

The [MuseScore import example](tests/artifacts/musescore-piano.pdf) demonstrates a written one-flat key signature, a local E-flat, chords, and independent grand-staff voices. Its [MusicXML input](plugins/musescore/examples/piano.musicxml) is included for testing. An [actual MuseScore-host export](tests/artifacts/musescore-native-piano.pdf) is also available.

## Architecture

```text
CLI ────────────────┐
Desktop · Tauri ────┼── Rust score model + notation profiles ── LilyPond ── PDF / SVG
MuseScore · QML ────┘                  │
                  via CLI + MusicXML  └── interoperable MusicXML export
```

| Location | Responsibility |
| --- | --- |
| `crates/music-core`, `midi-import`, `transcription` | Musical data and performance reconstruction. |
| `crates/musicxml-import` | Written notation imported directly into the score model. |
| `crates/notation-style`, `configuration`, `engraving` | Shared colours, shapes, validated profiles, and vector output. |
| `crates/cli`, `desktop/`, `plugins/musescore/` | The three user interfaces. |
| `resources/`, `tests/`, `docs/` | Built-in profiles and shapes, musical fixtures, validation, and guides. |

Read the [user guide](docs/user-guide.md), [configuration reference](docs/configuration.md), [architecture](docs/architecture.md), [engraving evaluation](docs/engraving.md), and [early-reader print guide](docs/early-readers.md).

## Development and verification

```sh
cargo fmt --all --check
cargo test --locked
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked -p engraving --test pipeline -- --include-ignored
```

The last command requires LilyPond. In `desktop/`, run `npm run build`, `npm test`, and `npm run test:e2e`. Browser tests require a host that permits Chromium processes. Tests check note conservation, musical timing, profiles, accidental spelling, custom noteheads, and vector export. [Validation notes](docs/validation.md) record completed checks and host-dependent limitations.

Contributions should keep musical data separate from presentation, report unsupported notation clearly, and include tests for nontrivial musical transformations. Add a focused description and relevant validation to pull requests.

## License

[GPL-3.0-or-later](LICENSE). LilyPond and MuseScore are separate applications with their own licences. Third-party example scores retain their source attribution; factory settings and vector shape sources live in `resources/`.

## Desktop preview

The built interface displaying an actual score generated by the Rust engraving pipeline. See [validation notes](docs/validation.md) for capture details.

![Solfeggio4Kids desktop application with a coloured sheet-music preview](docs/images/solfeggio4kids-desktop.png)
