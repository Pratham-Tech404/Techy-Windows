# Techy Windows

**An integrated Windows experience by Pratham Tech.**

Techy Windows brings a set of focused desktop applications together under one product identity.

## Products

### Dynamic Islet

A desktop companion that brings a compact, interactive island and optional dock to Windows.

- Product name: **Dynamic Islet**
- Former upstream project name: PixelPerch
- Location: `Notch/PixelPerch-main/`

### Files

A fast, modern file manager for Windows.

- Product name: **Files**
- Former upstream project name: rustyfiles
- Location: `Explorer/rustyfiles-main/`

## Product identity

Techy Windows and its included products are branded and presented by **Pratham Tech**.

The names above are the product-facing names. Internal source identifiers, package identifiers, build scripts, update channels, and installer metadata may still contain upstream project names while the rebrand is being completed. Do not assume a source-level rename is complete until those technical identifiers have been migrated and tested.

## Third-party software and notices

This repository incorporates upstream open-source projects. Rebranding does not transfer copyright ownership or remove licence obligations. Original copyright notices, licence texts, attribution, and required notices must be preserved. See the licence files within each product directory for the applicable terms.

Upstream projects:
- [PixelPerch](https://github.com/Rover1218/PixelPerch)
- [rustyfiles](https://github.com/gelenmedya/rustyfiles)

## Repository layout

```text
Techy-Windows/
├── Explorer/
│   └── rustyfiles-main/   # Files
├── Notch/
│   └── PixelPerch-main/   # Dynamic Islet
├── .github/
└── README.md
```

## Status

The umbrella Techy Windows identity and product names are established. App-level branding, icons, executable/package identifiers, installer presentation, update metadata, and build integration are separate migration tasks and must be verified before a branded release.
