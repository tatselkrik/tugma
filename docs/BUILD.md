# Building TugmaPH on Windows

Install Rust 1.95 or later with the x64 MSVC toolchain, Visual Studio C++ Build Tools and a Windows SDK. The desktop interface uses eframe and egui with the Glow renderer.

Run the following command from the repository root to build and open the application.

```powershell
cargo run --release --locked
```

Cargo downloads dependencies on the first build. Once cached, build and test offline with

```powershell
cargo build --release --locked --offline
cargo test --release --locked --offline
```

Launch `target\release\tugmaph.exe` to reopen the preview.
