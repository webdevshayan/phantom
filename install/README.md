# Windows installer

The installer is an NSIS script: a per-user GUI wizard with a Welcome page,
a custom data-directory page (text field plus Browse), an install-directory
page, and a Finish page with a Launch checkbox. It writes `phantom.exe`
plus `phantom.conf` (the chosen data directory, read by
`apps/desktop/src/infra/paths.rs` before the platform default applies),
registers a per-user uninstall entry, and keeps the data directory on
uninstall so user state is never destroyed by removing the program.

## Build locally

```
VERSION=0.1.0 install/build-installer.sh \
  target/x86_64-pc-windows-msvc/release/phantom.exe \
  phantom-desktop-0.1.0-setup.exe
```

Requirements: `makensis` (Debian packages `nsis` + `nsis-common` work
root-free via `dpkg-deb -x` with `NSISDIR` set) and a cross-compiled
`phantom.exe` from the documented pipeline (`docs/build-windows.md`).

## Silent installs

`/S` skips the wizard and installs with the default data directory.

## Verification gate

Release assets follow gate G5: the built setup exe ships with its byte
size and SHA-256 recorded in the release notes, and the release notes
state exactly what was verified statically (PE subsystem, NSIS compilation)
versus what awaits a real Windows machine (wizard walk-through, first
launch).
