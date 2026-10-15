# Linux development and packaging

## Prerequisites

Use the commands in the repository README and the [Tauri Linux prerequisites](https://v2.tauri.app/start/prerequisites/). Tested toolchains are Rust 1.96, Node 26 and LilyPond 2.26. Rust 2024 is enabled. Lockfiles are committed for Cargo and npm. The desktop needs GTK3, WebKitGTK 4.1, libsoup3, libxdo and a text font; the CLI only needs Rust and the external engraver.

Install LilyPond from a distribution that supplies 2.26+, or unpack its official generic Linux archive and add its `bin/` directory to PATH. You can also launch Solfeggio4Kids with `SOLFEGGIO4KIDS_LILYPOND=/absolute/path/to/lilypond`. This override identifies an executable; it is never interpreted as a shell command. Paths containing spaces work.

## Build

```sh
cargo build --release --locked -p solfeggio4kids-cli
cd desktop
npm ci
npm run build
npm run tauri build -- --bundles deb
```

The CLI binary is `target/release/solfeggio4kids`. The desktop binary and generated packages are under `target/release/` and `target/release/bundle/`. For an AppImage, use `npm run tauri build -- --bundles appimage` on a supported Linux build host; Tauri may download packaging tools during that build. GTK/WebKit libraries and LilyPond must be supplied by the target installation. LilyPond is not embedded in the frontend or downloaded at runtime.

Build Debian packages on the oldest supported Debian/Ubuntu runtime, not on Arch: linking on a newer rolling distribution does not produce a portable Debian binary. The Debian metadata requests `lilypond (>= 2.26)`. A generic archive does not satisfy the package manager's dependency database; use a distribution with that package or install the binary build and generic engraver together. Packaging dependencies and distribution availability need release testing before advertising a one-click installer for every Linux distribution.

The supplied workflow builds a Debian package on Ubuntu with a generic engraver for tests; package installation on a clean target and AppImage portability remain release checks. Windows/macOS have guarded platform viewer launch commands and shared musical libraries, but their packaging has not been tested.

## Offline builds and operation

A connected development machine can prepare dependencies:

```sh
cargo fetch --locked
cd desktop
npm ci
```

Cargo vendoring and an npm package cache can be transferred to an offline build machine along with the native prerequisites and official LilyPond distribution. Use `cargo build --offline --locked -p solfeggio4kids-cli` and `npm ci --offline` with a populated cache. This application does not require build tools for normal installed operation.

## Test requirements

Run core tests with `cargo test --locked`; use `cargo test --workspace --locked` when desktop native libraries are installed. Include the ignored engraving tests with LilyPond in PATH. Browser interaction tests require a functioning Chromium installation and a host that permits its sockets/processes. They use generated real conversions through an adapted desktop bridge; native dialog/printing integration still needs a desktop smoke test.
