# Melora Desktop

Melora Desktop is the Rust desktop music player for Windows, macOS, and Linux. It combines
local library playback with optional online music services and desktop integrations. User
preferences and library data are kept on the device. The application is licensed under
GPL-3.0-only; see the repository `LICENSE` and `THIRD_PARTY.md` for license and source notices.

Run this directory with `cargo run --release`. Release builds are created from tags named
`desktop-v<version>` by `.github/workflows/desktop-release.yml`.

The application code lives in `src/`; artwork, icons, themes, fonts and translations are in
`assets/` and `locales/`. Platform installers and portable packages are defined in `installer/`,
`linux/` and `macos/`.
