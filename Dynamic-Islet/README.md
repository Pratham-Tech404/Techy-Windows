# Dynamic Islet

**A Pratham Tech desktop companion for Windows.**

Dynamic Islet brings an interactive island to the top of the desktop, with an optional glass dock and quick-access panels.

## Build

Requirements: Rust (stable), the Windows SDK, and the Windows build tools required by the `windows` crate.

```powershell
cargo test
cargo build --release
```

The release executable is `target/release/dynamic-islet.exe`.

## Upstream and licence

Dynamic Islet is a modified fork of [PixelPerch by Rover1218](https://github.com/Rover1218/PixelPerch). The upstream MIT licence and required copyright notices are retained in this directory. Pratham Tech's rebranding does not claim ownership of the upstream code.
