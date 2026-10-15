# Using Solfeggio4Kids

## Open and check a score

Open the desktop application and choose **Open MIDI file**. Select the musical tracks in the left panel. Automatic mode chooses a single staff or piano grand staff; use the mode selector when you want to choose explicitly. MIDI can contain performance details rather than written notation, so read the review messages below the page.

Use Fit page, Fit width, zoom and page arrows to explore the score. The preview is vector artwork, so zooming does not blur the notes. PDF generation and preview use the same musical source and page settings.

## System appearance

The interface follows your system’s light or dark appearance and updates while open. Linux reads the desktop’s native colour-scheme preference as well as the GTK theme, even if WebKit reports light. The score stays on white paper with its original note colours, matching PDF and SVG exports. Appearance is independent of notation profiles. The MuseScore dialog follows its host Qt palette.

## Correct note lengths, hands and voices

Select **Edit notes**, then click a coloured note in the preview or choose one in the inspector. Choose its hand/staff or a voice. A source note split by ties is corrected as one identity. The inspector compares original and quantized start and length in quarter-note beats. Corrections are saved locally after a successful conversion and restored when reopening the unchanged MIDI at the same path.

To replace a confusing tied rhythm with a half note, select any tied piece, choose **Duration → Half note · blanche (2 beats)** and **Dots → No dot**. Whole, quarter, eighth and sixteenth notes are also available, with up to two dots. The correction replaces the complete source note's length before notation is reconstructed; its pitch, written accidentals and quantized start stay unchanged. Later notes keep their start times: shortening can leave rests, and extending can produce an additional voice. Notes crossing a bar line still require normal ties. No source note is discarded. **Restore automatic duration** resets only the length; **Restore automatic hand / voice** resets only staff and voice assignments. The refreshed preview, PDF, SVG and MusicXML use the same correction.

Hands do not have a strict middle-C boundary. For separate recordings, Settings → Musical notation lets you explicitly choose the left- and right-hand tracks. Use track assignments when a hand crosses the usual range. For merged recordings, inspect simultaneous wide chords and crossing passages carefully. If two overlapping notes with different lengths are forced into one voice, choose separate voices when prompted.

## Choose colours, shapes and names

Open **Settings → Notes & colours**. Click a colour swatch to open the platform's colour picker, or enter `#RRGGBB`. Each row identifies the pitch using your selected naming convention. Restore one colour with its reset button, or restore the entire palette. Fixed-do solfège is the factory default.

Under **Octave shapes**, select one of nine octave entries, then choose a filled/outlined shape pair in the gallery. Middle C is C4. Octave 5 normally uses squares. Double triangles are one notehead. The fallback selector covers unmapped octaves.

Changes automatically re-engrave the score. Save settings makes them persist at startup. Cancel restores the settings from when the window opened. Restore defaults resets the complete profile. Invalid colours, geometry or page dimensions produce an error and cannot be saved.

## Keep learning profiles

Under Profiles, save the current profile, create a new factory-based profile, duplicate current settings or rename a personal profile. Import/export uses readable TOML files. Creating or renaming a factory profile creates a user copy; the factory defaults remain recoverable through Restore defaults. Use Save settings after selecting the profile you want at startup.

## Print and share

Choose Large educational, Intermediate or Compact, then select A4, A3, Letter or custom dimensions and orientation. Settings → Page layout provides margins, notehead size, staff spacing, page numbers and systems per page. Changing size reflows the music.

Choose **Export PDF** for printing. **Print** opens the exact preview PDF in your local PDF viewer; choose its Print action. Use Actual size / 100% to keep the configured physical dimensions. Your printer may require a small margin even if a zero-margin PDF is allowed.

SVG export writes one vector file per page. MusicXML shares musical notation and colours with other editors; arbitrary octave geometries may look different in those editors. Use PDF or SVG when exact educational appearance matters.

## Troubleshooting

If engraving is unavailable, install LilyPond 2.26+ and check `solfeggio4kids doctor`. Very long or extremely dense files can exceed the documented processing limits; select fewer tracks or export a shorter section from your MIDI editor. A malformed MIDI file returns an error without replacing the previous score. If manually edited settings no longer load, validate them with `solfeggio4kids profiles validate`, or generate a fresh defaults file before replacing the invalid file.

Once installed, the application needs no connection. Music, recent file paths, profiles and corrections remain on your computer.
