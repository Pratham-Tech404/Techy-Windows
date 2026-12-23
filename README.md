# Techy Windows

**An integrated Windows experience by Pratham Tech.**

Techy Windows is a collection of desktop applications being brought together under one product identity. The current rebrand branch contains two Windows applications:

## Applications

### Dynamic Islet
An interactive desktop island and optional glass dock for Windows. Its source code is in `Dynamic-Islet/`.

Build from the repository root:

```powershell
cd Dynamic-Islet
cargo build --release --locked
```

### Files
A modern file manager for Windows. Its Rust workspace is in `Files/`.

Build the Windows application and its helper components from the repository root:

```powershell
cd Files
cargo build --release --locked -p rf-app -p rf-dialog -p rf-shellguard -p rf-elevate -p rf-launcher
```

The build requires a working Rust stable toolchain and the Windows build environment required by the projects' dependencies.

## Continuous integration

The GitHub Actions workflow in `.github/workflows/compile.yml` builds both applications for Windows x64. Successful workflow runs upload build artifacts named:

- `dynamic-islet-windows-x64`
- `files-windows-x64`

Artifacts are temporary CI outputs, not signed public releases.

## Repository layout

```text
Techy-Windows/
├── .github/workflows/   # Windows build workflow
├── Dynamic-Islet/      # Dynamic Islet source
├── Files/              # Files source workspace
└── README.md
```

## Upstream projects, licences and attribution

This repository contains modified versions of existing open-source projects. Product rebranding does not transfer ownership of upstream copyrights or remove licence obligations.

- Dynamic Islet is based on [PixelPerch](https://github.com/Rover1218/PixelPerch).
- Files is based on [rustyfiles](https://github.com/gelenmedya/rustyfiles).

Retain the relevant upstream copyright notices, licence files and required attributions. Consult the licence included with each application before modifying, redistributing or publishing it.

## Project status

This is an active rebranding and integration project. A successful source build does not by itself mean an application is ready for public distribution. Before publishing a release, verify the build and runtime behaviour on Windows, review the applicable licences, replace any remaining upstream-facing identity or package metadata as appropriate, and establish the correct signing and distribution identities.

## Development

Changes to the rebrand branch can be built locally using the commands above. The CI workflow can also be started manually from the repository's **Actions** tab.
