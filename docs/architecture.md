# Architecture and transcription decisions

## Dependency boundaries

| Component | Responsibility |
| --- | --- |
| `music-core` | Spelled pitches, typed IDs, rational note values, voices, measures, parts, staves, source references, validation |
| `midi-import` | Bounded SMF decoding with midly, track metadata, tempo maps, key release and sustain lengths |
| `musicxml-import` | Bounded partwise MusicXML decoding that retains written pitches, keys, durations, voices, and staves |
| `transcription` | Quantization, hand assignment, chord grouping, voice allocation, rests, duration splitting, ties, beams |
| `notation-style` | Seven canonical pitch identities, naming aliases, colours, octave mapping, validated vector shapes |
| `configuration` | Versioned TOML, factory profiles, validation, migrations, atomic persistence, song overrides |
| `engraving` | Replaceable `Engraver` trait, LilyPond implementation, MusicXML export, shared import/conversion entry point |
| `cli` | Arguments, progress messages, reports and export destinations |
| `desktop/src-tauri` | Local document state, command adapter, serialized engraving jobs, profile/correction persistence |
| `desktop/src` | Svelte controls, display names, vector preview and selection interaction |
| `plugins/musescore` | MuseScore Studio QML adapter: export written MusicXML and invoke the installed CLI |

The score model has no knowledge of MIDI libraries, TOML, Tauri, SVG or LilyPond. Rendering reads a score and a separate style. GUI and CLI call the same import, transcription, validation and engraving libraries. `engraving::import_score` dispatches MIDI to transcription and MusicXML directly to the score model. The desktop retains its imported MIDI data for repeated edits. The MuseScore plugin calls the CLI rather than maintaining another rendering implementation.

## Written notation from MuseScore

MuseScore exports an uncompressed, partwise MusicXML file. The importer reads written note steps and alterations, so a B-flat remains a B-flat and receives B's blue, rather than being respelled as an A-sharp and receiving A's indigo-violet. Rhythms, staff/voice assignments, and supported notation bypass automatic MIDI quantization and hand assignment. Imported notation has no invented MIDI source-event references; its score-note IDs are local to the imported score.

LilyPond reflows this musical data using the selected shared profile. It does not copy MuseScore's page layout or colour approximate MuseScore notehead groups. This route uses all nine existing vector glyphs, including hollow and filled variants. Unsupported notation is rejected or reported explicitly; the [plugin guide](../plugins/musescore/README.md) defines the current supported scope. The QML adapter and command launch are the only editor-specific pieces; the importer, model, profiles, validation, and engraver are reusable without MuseScore.

## Musical time and provenance

One quarter note is 960 ticks. Duration is a denominator, zero to two dots, and an optional tuplet ratio. Every voice fills every measure exactly. A note retains its MIDI track, note-on event, channel and stable ID across duration splitting. Tied segments retain that ID. Timing reports keep original and quantized endpoints.

MIDI tempo, meter and key changes are extracted. Missing initial meter and key receive explicit inferred defaults and warnings. Chromatic spelling prefers the recorded key (including E-sharp and C-flat where appropriate); MIDI cannot prove enharmonic intent. Printed hand, voice and spelling choices are interpretations, not original notation. Track names are evidence for hand assignment; unnamed merged material uses simultaneous pitch groups and smoothed hand centroids. The split setting initializes those centroids; it is not a hard middle-C boundary.

## Reconstruction

Automatic quantization chooses the nearest sixteenth or triplet subdivision per endpoint. Selectable regular grids and eighth-note triplets are available. Strength blends performance endpoints toward the chosen grid; the final exact notation grid is 20 ticks. Very short collapsed notes are retained and warned about. Rhythms beyond binary subdivisions and triplets are not automatically identified as quintuplets or septuplets; the core representation supports other exact ratios for future transcription strategies.

Notes with identical start, end, staff and manual voice preference form a chord. Remaining intervals are assigned to non-overlapping voices, preferring melodic continuity. Manual voices are reserved first. Different note lengths in a simultaneous chord use separate voices. Rests fill gaps; notes split at measure boundaries and awkward beat positions with ties. Beaming groups short notes within beats, using dotted-quarter beats in compound meter. Signature changes inside a bar create explicit partial measures and warnings.

A two-staff part exists from the outset. Named or explicitly selected tracks can cross any pitch boundary. Manual hand and voice corrections address source IDs; overlapping incompatible notes forced into one voice return an actionable error. Voice allocation is deterministic, not a musicological optimum.

## Resource boundaries and jobs

SMF type 0 and 1, metrical and SMPTE timing are supported. Type 2 contains independent songs and is rejected with an export suggestion. Limits are 16 MiB input, 2 MiB track data, 500,000 events, 50,000 notes, 128 tracks, 20,000 quarters, 4,096 measures and 32 voices per staff, and 200,000 expanded note segments/rests. Excess input is rejected rather than truncated. Tempo conversion uses precomputed segments and binary search; reconstruction visits only intervals relevant to a measure.

Desktop engraving runs off the UI thread, one job at a time. Changed settings are debounced and stale responses are ignored. Export checks the preview's render key, so it cannot silently export a different cached score. Each job uses a temporary directory and bounded output. Each LilyPond pass has a 90-second wall-clock timeout; Unix children share a killable process group with CPU, address-space and output-file limits. Windows/macOS packaging and equivalent process limits remain unvalidated.
