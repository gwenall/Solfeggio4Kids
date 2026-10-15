# Generated review artifacts

Rebuild with `cargo build -p cli` and `python3 scripts/render-examples.py`, with LilyPond 2.26+ available. These files are generated from the fixture MIDIs through the actual shared Rust pipeline.

| Example | PDF | SVG |
| --- | --- | --- |
| Simplified nursery melody, 12-bar variant, large A4 | [PDF](baa-baa-black-sheep.pdf) | [SVG](baa-baa-black-sheep.svg) |
| Handwritten Baa Baa Black Sheep reference, 36 notes, large A4 | [PDF](baa-baa-black-sheep-reference.pdf) | [SVG](baa-baa-black-sheep-reference.svg) |
| Closer photo layout, large staves and upward stems, one A4 page | [PDF](baa-baa-black-sheep-photo-style.pdf) | [SVG](baa-baa-black-sheep-photo-style.svg) |
| First steps, larger notes and two bars per line, two A4 pages | [PDF](baa-baa-black-sheep-first-steps.pdf) | [Page 1](baa-baa-black-sheep-first-steps-1.svg), [page 2](baa-baa-black-sheep-first-steps-2.svg) |
| Oval heads and bold hollow outlines: whole/half/short notes and mixed-shape chords | [PDF](notehead-readability.pdf) | [SVG](notehead-readability.svg) |
| Une jeune fillette, source-assisted reconstruction, 36 notes | [PDF](une-jeune-fillette.pdf) | [Page 1](une-jeune-fillette-1.svg), [page 2](une-jeune-fillette-2.svg) |
| Une jeune fillette, complete upper voice from the source, 47 notes | [PDF](une-jeune-fillette-main-droite.pdf) | See `une-jeune-fillette-main-droite*.svg` |
| Une jeune fillette, repeats unfolded, 72 notes | [PDF](une-jeune-fillette-reprises.pdf) | See numbered `une-jeune-fillette-reprises-*.svg` pages |
| Two-hand piano, chords and independent voices | [PDF](two-hand-piano.pdf) | [SVG](two-hand-piano.svg) |
| Direct MusicXML import: written flats, grand staff, chords and voices | [PDF](musescore-piano.pdf) | [SVG](musescore-piano.svg) |
| Native MuseScore 4.7.5 plugin API/export check, same written flats | [PDF](musescore-native-piano.pdf) | [SVG](musescore-native-piano.svg) |
| Nine actual octave mappings, multipage A3 | [PDF](nine-octaves.pdf) | [Page 1](nine-octaves-1.svg), [page 2](nine-octaves-2.svg) |
| Dense mixed-shape seconds and independent bass voices | [PDF](dense-mixed-chords.pdf) | [SVG](dense-mixed-chords.svg) |
| Dotted rhythms and triplets | [PDF](dotted-tuplets.pdf) | [SVG](dotted-tuplets.svg) |
| All nine glyphs in treble/bass, filled/hollow and stem/beam contexts | [PDF](engraving-study.pdf) | [Page 1](engraving-study-1.svg), [page 2](engraving-study-2.svg) |

Each MIDI example also has `.musicxml`, `.json` and `.ly` companions. JSON reports expose source IDs, inferred assignments, exact musical structure, original/quantized timing and warnings. The controlled engraving study deliberately varies shapes at repeated pitches to test geometry independently of octave selection.

For Une jeune fillette, the photographed sketch is approximate and several notes/rhythms have been reconstructed from an existing edition. Read the [transcription decisions and source](../../docs/une-jeune-fillette.md) before treating it as a literal transcription. Its first-steps rendering preserves the requested transparent hollow heads and first-page title.

The new reference example is manually transcribed from the supplied photograph. It is separate from the earlier 12-bar variant and the downloaded MIDI, whose last four bars differ from the photograph. See the [measure-by-measure comparison](../../docs/reference-comparison.md) for musical differences and visual limitations. The photo-style and first-steps variants share that reference's musical data; each has its own PDF/SVG, JSON report, MusicXML and LilyPond source. Their later readability refinement uses upright ovals and thicker hollow outlines. See [early-reader layouts](../../docs/early-readers.md) for the print settings.

[Desktop preview](desktop-preview.png) and [shape gallery](desktop-shapes.png) are screenshots of the compiled frontend displaying actual generated artifacts through a fixed local preview adapter. See the [validation record](../../docs/validation.md) for the distinction between these visual checks, automated musical tests and pending native interaction tests.
