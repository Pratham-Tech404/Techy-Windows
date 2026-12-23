# Files

**A Pratham Tech file manager for Windows.**

Files is the file-management component of Techy Windows. The included source supports the Windows application and its supporting shell components, with a macOS build path retained in the upstream codebase.

## Build on Windows

Requirements: Rust stable, the Windows SDK, and the dependencies listed in the workspace manifests.

```powershell
cargo test
cargo build --release -p rf-app
```

The primary Windows executable target is `files.exe`.

## Build on macOS

```bash
macos/build.sh release
```

## Upstream and licence

Files is a modified fork of [rustyfiles by Gelen Medya](https://github.com/gelenmedya/rustyfiles). The upstream licence, copyright notices, and required attribution remain in this directory. Pratham Tech's rebranding does not claim ownership of upstream code.
