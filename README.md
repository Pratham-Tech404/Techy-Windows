# Techy Windows

**An integrated Windows experience by Pratham Tech.**

Techy Windows brings focused desktop applications together under one product identity.

## Products

### Dynamic Islet
An interactive desktop island and optional glass dock for Windows.

Source: `Dynamic-Islet/`

### Files
A fast, modern file manager for Windows.

Source: `Files/`

## Branding and upstream notices

The product-facing names, application metadata, executable targets, installer scripts, and source tree are being migrated to Pratham Tech branding.

This repository contains modified forks of upstream open-source projects. Original copyright notices, licence files, and required attributions remain in place. Rebranding does not transfer copyright ownership.

- Dynamic Islet is based on [PixelPerch](https://github.com/Rover1218/PixelPerch).
- Files is based on [rustyfiles](https://github.com/gelenmedya/rustyfiles).

See each product's `LICENSE` file for its applicable licence.

## Repository layout

```text
Techy-Windows/
├── Dynamic-Islet/   # Dynamic Islet application source
├── Files/           # Files application source
├── .github/
└── README.md
```

## Release readiness

The source-level product names and several build/package identifiers have been migrated. A branded release still requires a clean build and test on Windows, refreshed Pratham Tech icons/assets, and new package-signing / Microsoft Store identities where the upstream package identity is currently retained. Do not distribute the existing upstream-signed binaries as Pratham Tech releases.
