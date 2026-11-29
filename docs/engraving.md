# Engraving backend evaluation

## Decision

Use **LilyPond 2.26+** for the initial backend. Its [custom stencil support](https://lilypond.org/doc/v2.26/Documentation/snippets/tweaks-and-overrides-_002d-generate-special-note-head-shapes.html) allows reusable path noteheads while retaining LilyPond's chord collision handling, ledger lines, stems, flags, beams, ties, polyphony and grand-staff alignment. The Rust `Engraver` trait keeps this decision replaceable.

The executed [engraving study](../tests/fixtures/engraving-study.ly) places every shape in treble and bass staves with up/down stems, quarters, halves, wholes, beamed eighths/sixteenths, ledger notes, mixed-shape chords, and two independent voices per staff. Review its [PDF](../tests/artifacts/engraving-study.pdf) and numbered SVG pages in [artifacts](../tests/artifacts). It is a controlled geometry study: the shape is deliberately varied at repeated pitches, independently of the normal octave-selection rule. The MIDI examples exercise the actual octave mapping.

## Geometry

Paths use positive-up staff-space coordinates. `resources/shapes/registry.json`, the Rust built-ins and the study's Scheme definitions are checked for agreement. All nine identifiers remain distinct. A double triangle is one stencil with two closed subpaths and one musical note identity. The two triangles are stacked vertically and overlap, like the keyboard stickers (a fir-tree outline pointing down for octave 2, up for octave 7). Octave 0 uses a slanted elongated hexagon, also from the stickers. The former octave-0 `oval` stays available as a built-in so saved profiles that name it remain valid.

Quarter notes and shorter use filled paths. Half and whole notes use a coloured outline over an explicit white vector interior; staff lines do not run through the hollow centre. Each shape supplies a normalized stem attachment. Registry paths are centred for reuse in the gallery; the LilyPond adapter translates each stencil to a left-edge origin, which its chord-second displacement algorithm requires. A dense-chord regression checks the resulting spacing numerically. Whole notes retain the octave geometry and receive no stem. Stencil extents participate in professional spacing. The notehead scale is bounded to keep shapes near normal staff proportions. Dense seconds and unusual hand crossings still warrant visual review at the intended print size.

## Pages and matching output

PDF and SVG are generated from the same escaped LilyPond source. SVG is the desktop preview; PDF retains vector paths and embedded notation/text fonts. Page dimensions and margins use millimetres. Explicit width/height with `landscape = ##f` avoids a landscape rotation mismatch observed with the bundled Ghostscript build. Presets set staff size, spacing and a physical-width-dependent maximum number of bars per system; LilyPond can break earlier when music needs more room.

A3, A4, Letter and custom pages use actual layout reflow. Page navigation supports multipage output. `--also-svg` exports preview pages alongside the PDF from one rendering operation. Metadata is emitted only as escaped strings. Shape paths accept bounded numeric M/L/C/Z primitives, never executable Scheme. The process receives argument arrays and no shell interpolation.

## MusicXML portability

MusicXML 4.0 export preserves pitch, rhythm, chords, voices, staves, clefs, keys, meters, tempo changes, ties, dots, beams, tuplet ratios, colours and page dimensions. Standard shapes use standard notehead values; unsupported geometries use `other` with named `other-notation` and octave metadata. MusicXML cannot portably embed these exact arbitrary vector noteheads. Other editors may display conventional heads or substitute glyphs; PDF/SVG are the authoritative educational rendering. The actual piano export was validated against the [official 4.0 schema](https://www.w3.org/2021/06/musicxml40/listings/musicxml.xsd/).

No alternative layout engine is currently justified by the proof of concept. Exact external-editor appearance and photographic matching remain separate visual validation tasks.
