# Large print and the handwritten reference

Time signatures always use explicit numbers, such as **4/4** and **2/2**, rather than C or cut-time symbols. In 4/4, count four quarter-note beats per measure; shorter or longer notes change the number of noteheads.

The visual target is the photographed sheet's simple vocabulary: coloured notes, an octave-5 square, hollow long notes, familiar staff lines and consistent upward stems. Two vector layouts now use the same separately transcribed 36-note reference MIDI.

| Layout | Purpose | Output |
| --- | --- | --- |
| Photo style | Three lines with 3 + 3 + 2 bars, large staves, upward stems, a first-page title and no tempo clutter | [One-page PDF](../tests/artifacts/baa-baa-black-sheep-photo-style.pdf), [SVG](../tests/artifacts/baa-baa-black-sheep-photo-style.svg) |
| First steps | Two bars per line and four bars per page; more room to point and fewer notes visible on each page | [Two-page PDF](../tests/artifacts/baa-baa-black-sheep-first-steps.pdf), [SVG page 1](../tests/artifacts/baa-baa-black-sheep-first-steps-1.svg), [page 2](../tests/artifacts/baa-baa-black-sheep-first-steps-2.svg) |

Both use 56-point staves instead of the previous large preset's 32 points. Following the requested refinement, octave-4 heads are now gently oval, with their long axis exactly horizontal, without inclination. Their vertical thickness was increased by about 18% while retaining the same width. Half and whole notes have a doubled coloured outline (0.24 staff spaces instead of 0.12); their interiors are transparent, so staff and ledger lines remain visible. Filled heads retain the thinner edge. The C5 square and other octave assignments stay distinct. The factory Original Piano profile retains its original circles.

The oval is stored as a reusable `horizontal_oval` SVG shape in the First steps profile. It can be selected or reassigned in the octave gallery. Page layout exposes hollow-outline thickness independently of note size. The [readability study](../tests/artifacts/notehead-readability.pdf) includes an actual whole note, half notes, beamed notes and mixed oval/square chords. Automated rendering checks exercise both stem directions.

For a two-year-old, use this as a shared matching and pointing activity. Start with only two to four notes visible, covering the remaining notes with a blank sheet if useful. An adult can point underneath each note while playing or singing. The larger print is a design proposal to try with the child; no age-specific learning benefit has been measured.

Leave note-name labels off initially: the printed words add another thing to look at, while the colours and shapes already identify the keys. Keep the palette consistent with the keyboard. Avoid adding decorative icons inside the score. Exact pigment matching is not possible from an uncalibrated photograph; the settings' seven colour pickers remain available for matching the actual keyboard in person.

Choose **first-steps** from the application's profile selector. Page layout exposes staff size, bars per line and printed markings; Musical notation exposes tempo marks and stem direction. Print at **actual size / 100%** for the intended physical dimensions.

```sh
solfeggio4kids convert song.mid --profile first-steps --title "Ba ba Black Sheep" --output song.pdf --also-svg
```

The photo-style example applies `tests/artifacts/photo-layout.toml` to that profile, restoring three bars per line and reducing the space between systems so the whole melody fits one page. Both layouts are real Solfeggio4Kids PDF/SVG exports, and the same musical score is used in both. The originally downloaded arrangement remains a separate test: its musical differences are recorded in the [comparison](reference-comparison.md).
