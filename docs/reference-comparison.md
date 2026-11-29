# Handwritten Baa Baa Black Sheep comparison

## 29 November 2026: drawing and keyboard are the reference

Gwen's coloured-pencil drawing of Baa Baa Black Sheep and his labelled keyboard are the source of truth for colours and shapes. Colours were measured, not estimated: the median of the most saturated half of each note head's pixels in the drawing, and of each sticker on the keyboard after white-balancing on the white keys.

| Note | Drawing (pencil) | Keyboard sticker | Old factory value | New factory value |
| --- | --- | --- | --- | --- |
| C | #E04C5A, hue 354 | #FC724C, hue 13 | #E94B4B, hue 0 | unchanged |
| D | #FB7A40, hue 19 | #FFA83B, hue 33 | #F29135, hue 28 | unchanged |
| E | #FAE106, hue 54 | #F3E141, hue 54 | #F2D235, hue 50 | unchanged |
| F | #4B2921–#643F36, hue 11, lightness 0.25 | #694824, hue 32, lightness 0.28 | #80583D, lightness 0.37 (too light) | #5D3B28 dark brown |
| G | #2A6656, hue 163, lightness 0.30 | #3F927A, hue 163 | #429963, hue 143 (too yellow-green) | #307E66 pine green |
| A | #414399–#51519F, hue 239, lightness 0.45 | #4A336C, hue 264, lightness 0.31 | #9164AC, hue 278, lightness 0.53 (light purple) | #46388A dark indigo-violet |
| B | #3474D0, hue 215 | #148FFF, hue 209 | #387BD0, hue 214 | unchanged |

A is now clearly darker and bluer than before, and still clearly darker than B, as in the drawing.

Octave shapes read on the keyboard, octave by octave:

| Octave | Keyboard sticker | Before | After |
| --- | --- | --- | --- |
| 0 (A0, B0) | slanted elongated hexagon | horizontal oval | `hexagon` |
| 1 | semicircle, flat side up | same | unchanged |
| 2 | two triangles pointing down, stacked vertically | two triangles side by side | stacked |
| 3 | triangle down | same | unchanged |
| 4 | circle | same | unchanged |
| 5 | square | same | unchanged |
| 6 | triangle up | same | unchanged |
| 7 | two triangles pointing up, stacked vertically | two triangles side by side | stacked |
| 8 (C8) | semicircle, flat side down | same | unchanged |

Already matching the drawing, and unchanged: half notes are hollow and outlined in the note colour, other notes are filled; the C5 square; stems and beams are black; ledger lines through C4; the eight-bar reading below. The drawing has upward stems throughout, no tempo and no bar numbers: the First steps profile (and the photo-style render) does this, while the general `original-piano` profile keeps automatic stems, a tempo mark and bar numbers. The drawing has no accidentals, so the accidental colour rule (an accidental takes the colour of its written letter) is not tested by it.


Reviewed on 15 October 2026 against the supplied `21052.jpg`. This is a manual reading of the photographed notation, checked against Solfeggio4Kids's score JSON and generated SVG/PDF. The previously downloaded MIDI was not changed to disguise differences.

## Rendering and larger print

The [photo-style PDF](../tests/artifacts/baa-baa-black-sheep-photo-style.pdf) now follows the photograph's three-line layout with larger staves, upward stems, four hollow half notes and the red C5 square. The [First steps PDF](../tests/artifacts/baa-baa-black-sheep-first-steps.pdf) keeps the same musical and visual vocabulary, spreading it across two pages with two bars per line. Both use the independently transcribed photo melody, rather than changing the downloaded arrangement. See [early-reader layouts](early-readers.md) for the print settings and a suggested pointing activity. The local [interactive comparison](../tests/artifacts/local-baa-test/comparison.html) shows the photograph beside either layout.

The visual differences listed below describe the earlier standard large render. The two newer layouts use a readable title on the first page, omit tempo markings and use upward stems. Exact colour and physical-size matching remain uncalibrated.

A later requested refinement gives the two newer layouts horizontal oval heads without inclination and doubled outlines for half/whole notes. These are deliberate readability adjustments to the reference style, rather than a claim of exact photographic reproduction. The red C5 square is retained.

## Musical result

The photograph and downloaded MIDI agree in bars 1–4. Bars 5–8 differ as follows. Durations are quarter (`q`), eighth (`e`), dotted quarter (`dq`) and half (`h`); scientific pitch notation uses C4 for middle C.

| Bar | Photograph | Downloaded MIDI after rhythm quantization |
| --- | --- | --- |
| 5 | G4 q, G4 e, G4 e, F4 q, F4 q | G4 q, G4 e, G4 e, F4 q, F4 e, F4 e |
| 6 | E4 q, E4 e, E4 e, D4 h | E4 q, E4 e, E4 e, D4 dq, D4 e |
| 7 | G4 q, G4 e, G4 e, F4 e, F4 e, F4 e, F4 e | G4 q, G4 e, G4 e, F4 e, G4 e, A4 e, F4 e |
| 8 | E4 q, E4 e, E4 e, D4 h | E4 q, D4 e, D4 e, C4 h |

As written, the photograph contains 36 notes in eight complete 4/4 bars and ends on Ré4 (D4). The downloaded melody contains 38 notes and ends on Do4 (C4). The last photographed note is orange and below the staff's bottom E4 line, supporting the D4 reading. This comparison retains the handwritten ending; it does not replace it with a conventional tonic ending.

These later-bar differences are in the musical input. They are separate from the automatic quantization and staff-assignment problems already found with the downloaded piano MIDI.

## Educational appearance

| Feature | Comparison |
| --- | --- |
| Note colours | C red, D orange, E yellow, F dark brown, G pine green, A dark indigo-violet, B blue. Since 29 November 2026 the factory values are sampled from the drawing and the keyboard stickers; see below. |
| Octave shapes | The photograph shows circles for octave 4 and a red square for C5. The photo transcription produces 35 circles and one square. This image cannot validate the seven other octave geometries. |
| Filled/hollow heads | Four hollow half notes in the photograph: G4 in bar 2, C4 in bar 4, D4 in bars 6 and 8. All four are hollow in the photo-based render; its other 32 heads are filled. The downloaded melody has only three half notes. |
| Staff position and rhythm | Photo-based render matches the manual eight-bar reading, including ledger-line C4, eighth-note pairs and the D4 ending. |
| Stem directions | The photograph uses upward stems throughout. LilyPond chooses downward stems for the beamed C5–A4 pair in bar 2. Both communicate the same pitches and durations. |
| Layout | Both use three systems with 3 + 3 + 2 bars. The photograph has larger notation relative to its visible page and less surrounding whitespace. Camera crop prevents a reliable physical-size comparison. |
| Additional markings | The render includes a filename-derived title and an assumed 120 BPM mark. No tempo is visible in the photograph. |

## Separate photo-based test

The [reference MIDI](../tests/fixtures/baa-baa-black-sheep-reference.mid) is a new manual transcription of the photograph, distinct from the downloaded MIDI and the earlier simplified 12-bar fixture. Rebuild it with `python3 scripts/generate-fixtures.py`. Its tempo and C-major signature are explicit fixture assumptions; the photo shows no tempo or key accidentals.

Solfeggio4Kids processed this MIDI using `original-piano`, single staff, large preset and A4 landscape, with its default automatic quantization and no staff corrections:

```sh
target/debug/solfeggio4kids convert tests/fixtures/baa-baa-black-sheep-reference.mid \
  --profile original-piano --mode single --preset large --paper A4 \
  --output tests/artifacts/baa-baa-black-sheep-reference.pdf --also-svg \
  --report tests/artifacts/baa-baa-black-sheep-reference.json
```

Review the [PDF](../tests/artifacts/baa-baa-black-sheep-reference.pdf), [SVG](../tests/artifacts/baa-baa-black-sheep-reference.svg) and [preview](../tests/artifacts/baa-baa-black-sheep-reference.png). This demonstrates the photograph's musical reading through the application, rather than a successful photographic match from the different downloaded arrangement.

Eleven pipeline tests pass, including real engraving, note conservation, the exact-pitch/duration reference test and presentation changes that preserve music and polyphonic stem directions. The actual reference SVG has 36 selectable note IDs, 35 circles, one square and four hollow heads. The PDF is one vector A4 landscape page with no embedded raster images. Exact sticker proportions, physical print fidelity and the remaining seven shapes still require their respective references or printing checks.
