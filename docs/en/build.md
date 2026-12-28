# Build from source

[Pulse](../../README.md) · [Русский](../ru/build.md)

Use Windows x64, PowerShell, Python 3.10+ and stable x64 Rust with rustfmt and Clippy. For MSVC install C++ Build Tools and Windows SDK. For GNU put GCC and binutils including `as` and `dlltool` on PATH. The SSH dependency builds native code.

From the repository root, preferably in a separate Python environment outside the source tree, run the following.

```powershell
python -m pip install lupa==2.9
cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
./BUILD.ps1
```

The script runs Python, Lua and Rust tests and audits, then packages the client with Windows resources. Look in `dist/1.0/` for `Pulse.exe`, ZIPs and checksums. With a populated Cargo cache, use `-Offline`. To preview offline, close other Pulse instances and run `./dist/1.0/Pulse.exe --demo` without saving.

For setup and the update manifest, install Inno Setup 6 with Russian language support and run `./BUILD.ps1 -Installer`. Pass `-Iscc` with the full compiler path if needed. Local builds are unsigned by default. [Contribution guide](../../CONTRIBUTING.md)
