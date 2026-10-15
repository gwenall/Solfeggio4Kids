# Linux development and packaging

## Prerequisites

Use the commands in the repository README and the [Tauri Linux prerequisites](https://v2.tauri.app/start/prerequisites/). Tested toolchains are Rust 1.96, Node 26 and LilyPond 2.26. Rust 2024 is enabled. Lockfiles are committed for Cargo and npm. The desktop needs GTK3, WebKitGTK 4.1, libsoup3, libxdo and a text font; the CLI only needs Rust and the external engraver.

The README lists Arch Linux and Debian/Ubuntu installation commands. Install
native packages before running `npm run tauri dev`, then verify them:

```sh
pkg-config --modversion webkit2gtk-4.1 javascriptcoregtk-4.1
lilypond --version
```

Arch's `webkit2gtk-4.1` supplies the libraries, both `.pc` files and the WebKit
helper processes. Debian/Ubuntu needs `libwebkit2gtk-4.1-dev` for development.
If either `.pc` file is missing, install the corresponding package. A missing
`WebKitNetworkProcess` means the runtime is incomplete; adding a library search
path does not install these helper executables.

### Permanent LilyPond installation

Prefer the system package when it provides LilyPond 2.26 or newer. For example,
on Arch:

```sh
sudo pacman -S --needed webkit2gtk-4.1 lilypond
```

Solfeggio4Kids then finds `lilypond` on `PATH`; no environment override is
needed to launch the desktop app or CLI.

If your distribution supplies an older LilyPond, unpack its
[official generic archive](https://lilypond.org/download.html) into a permanent
location, such as `~/.local/opt/lilypond-2.26.0/`. Add its executable directory
to your shell startup file (`~/.zshrc` for zsh), using the version you installed:

```sh
export PATH="$HOME/.local/opt/lilypond-2.26.0/bin:$PATH"
```

Open a new terminal and verify `lilypond --version`. Alternatively, set
`SOLFEGGIO4KIDS_LILYPOND` to that installation's absolute executable path.
This override identifies an executable and is never interpreted as a shell
command; paths containing spaces work. Normal installation does not depend on
`/tmp`, `LD_LIBRARY_PATH`, or a custom `PKG_CONFIG_PATH`.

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
