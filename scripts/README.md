# Development scripts

These optional maintenance scripts regenerate committed test inputs and review artifacts. The application’s conversion logic lives in Rust; Python is not a runtime dependency or a requirement for ordinary builds. Existing fixtures are included in the repository.

From the repository root, with Python 3 and LilyPond 2.26+ installed:

```sh
python3 scripts/generate-fixtures.py
cargo build --locked -p solfeggio4kids-cli
python3 scripts/render-examples.py
```

`generate-fixtures.py` writes deterministic MIDI test fixtures. `generate-engraving-study.py` prepares the custom-notehead LilyPond study. `render-examples.py` invokes the Rust CLI and LilyPond to regenerate the PDFs, SVGs and intermediate reports in `tests/artifacts/`. Review generated changes before staging; avoid committing incidental exports.

The screenshot helper (`npm run screenshot:prepare` in `desktop/`) uses Python 3.11+ only to read a TOML profile. It captures the actual built Svelte frontend with real CLI-generated notation through a temporary desktop-message adapter; it is not part of the shipped application.
