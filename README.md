# Techy Windows

**A Pratham Tech project bringing desktop applications together under one identity.**

Techy Windows is being developed as an integrated Windows experience. The repository's default `main` branch currently preserves the original source-project folders, while the newer product rebrand and consolidated layout are maintained on the `rebrand/pratham-tech-identity` branch.

## Applications

- **Files** — a modern Windows file manager, based on the open-source [rustyfiles](https://github.com/gelenmedya/rustyfiles) project.
- **Dynamic Islet** — an interactive desktop island and optional glass dock for Windows, based on [PixelPerch](https://github.com/Rover1218/PixelPerch).

## Branches

### `main`
The default branch contains the earlier source layout:

```text
Techy-Windows/
├── Explorer/
│   └── rustyfiles-main/
└── Notch/
    └── PixelPerch-main/
```

### `rebrand/pratham-tech-identity`
The rebrand branch contains the consolidated product layout, updated application identity, and Windows build workflow:

```text
Techy-Windows/
├── .github/workflows/
├── Dynamic-Islet/
├── Files/
└── README.md
```

For the current rebranded source and build instructions, see the [rebrand branch](https://github.com/Pratham-Tech404/Techy-Windows/tree/rebrand/pratham-tech-identity).

## Build status and releases

The rebrand branch includes a GitHub Actions workflow for Windows x64 builds. CI artifacts are development outputs and should not be treated as signed public releases. Verify builds, runtime behaviour, licensing, application metadata and signing before distributing software.

## Licences and attribution

This repository includes modified upstream open-source projects. Rebranding does not transfer copyright ownership or remove licence obligations. Preserve the upstream copyright notices, licence files and required attributions, and consult the licence in each project before modifying or redistributing it.

- [rustyfiles](https://github.com/gelenmedya/rustyfiles)
- [PixelPerch](https://github.com/Rover1218/PixelPerch)

---

Maintained as part of the Techy Windows project by Pratham Tech.
