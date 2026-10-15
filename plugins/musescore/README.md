# Solfeggio4Kids for MuseScore Studio

Generate the same educational vector PDF/SVG as the desktop app and CLI from an existing MuseScore score. The plugin exports **MusicXML**, preserving written notes and accidentals rather than reconstructing them from MIDI. Your open MuseScore score is not edited.

## Requirements and installation

- MuseScore Studio **4.4 or newer in the 4.x series**, with its Qt 6 QML plugin system.
- The `solfeggio4kids` CLI and LilyPond 2.26+ installed locally.
- Linux is the initial target. Host integration on Windows/macOS is not validated.

From the repository root, install the converter:

```sh
cargo install --path crates/cli --locked
```

Find the **Plugins folder** in MuseScore's Preferences, then copy `Solfeggio4Kids.qml` into a new `Solfeggio4Kids/` subfolder there. Copy only this QML file; the `tests/` folder contains fake host types for automated tests and must not be installed. Restart MuseScore, enable **Solfeggio4Kids · coloured PDF** under **Home → Plugins**, and open it from **Plugins** with a score open.

Enter the full converter path if MuseScore does not inherit your terminal's PATH, for example `/home/you/.cargo/bin/solfeggio4kids`. Select a profile (`first-steps`, `original-piano`, or a saved custom profile), set the output PDF path and choose **Generate coloured PDF**. Profiles are shared with the desktop and CLI under `$XDG_CONFIG_HOME/solfeggio4kids/` (normally `~/.config/solfeggio4kids/`). Set `SOLFEGGIO4KIDS_LILYPOND` before starting MuseScore if LilyPond is outside PATH.

The default profile uses thick transparent hollow heads, horizontal oval heads in octave 4, explicit numerical time signatures and a title on the first page. Other profiles retain their own settings. SVG export writes one file per page when necessary. PDF replacement requires an explicit checkbox; generated companion SVG pages use the converter's normal replacement behavior.

## What is preserved

The shared importer retains spelled pitches (including flats, sharps and double accidentals), key/time changes at measure boundaries, treble/bass staves, measures and pickups, chords, voices, durations/dots/tuplets, rests, ties, principal beams and tempo changes. Colour follows the written note letter. All nine octave shapes use the existing vector engraving backend.

The score model does not yet represent every MuseScore feature. Grace/cue/percussion notes, transposing instruments, octave shifts, clef changes, unusual clefs/staves, compressed MXL, repeats/navigation/voltas, hidden notes and unsupported rhythms are rejected with an explanation. **Unfold repeats and export sounding pitches first** when applicable. Slurs, lyrics, articulations, dynamics, hairpins, ornaments and pedal markings produce visible omission warnings. Partial beam hooks produce a warning. Existing page breaks/layout are reflowed using the selected profile. This is an educational re-engraving, not a lossless replacement for MuseScore's native export.

An original [three-measure piano example](examples/piano.musicxml) exercises a one-flat key signature, a separate E♭, independent voices, chords and a grand staff:

```sh
solfeggio4kids convert plugins/musescore/examples/piano.musicxml \
  --profile first-steps --output piano.pdf --also-svg
```

## Validation and API references

```sh
cargo test -p musicxml-import --locked
QT_QPA_PLATFORM=offscreen /usr/lib/qt6/bin/qmltestrunner \
  -input plugins/musescore/tests -import plugins/musescore/tests/imports
```

The Rust importer and conversion pipeline are tested. The QML test harness validates argument isolation, MusicXML export selection, completion/error handling and paths with spaces/reserved characters using fake host objects.

The actual export path also passed in **MuseScore Studio 4.7.5, build 260831071**. A temporary headless copy changed only the plugin's dialog type and supplied test paths, then called its existing `exportScore()` and waited for completion. Real MuseScore QML, FileIO, MusicXML export, QProcess, the installed converter and LilyPond generated a [vector PDF](../../tests/artifacts/musescore-native-piano.pdf) and [SVG](../../tests/artifacts/musescore-native-piano.svg); the completion handler reported success. A separate native MusicXML round trip retained the one-flat key and explicit E-flat. The [native-exported MusicXML](../../tests/artifacts/musescore-native-piano.musicxml) is included as evidence. The interactive dialog and other MuseScore versions still need a manual smoke test.

The implementation follows the [official Qt 6 plugin porting notes](https://musescore.org/en/node/337468), [MuseScore's argument-list process API](https://github.com/musescore/MuseScore/pull/20921), and [the 4.5.2 implementation of FileIO/QProcess](https://github.com/musescore/MuseScore/blob/v4.5.2/src/framework/extensions/api/v1/util.h). External programs are launched with separate arguments, without shell interpolation. No account, web service or background server is involved. Newer extension APIs are documented separately in the [MuseScore API index](https://musescore.github.io/).
