# อย่าพึ่งโดนเน็ต

Windows game performance monitor using Rust, Tauri 2, and TypeScript. Windows 11 x64 is the primary validation platform. Windows 10 compatibility is best-effort.

## Windows development setup

1. Install **Build Tools for Visual Studio**. In Visual Studio Installer, select **Desktop development with C++** and verify that **MSVC C++ x64/x86 build tools** and a **Windows 11 SDK** are selected. [Microsoft downloads](https://visualstudio.microsoft.com/downloads/) · [Workload components](https://learn.microsoft.com/en-us/visualstudio/install/workload-component-id-vs-build-tools)
2. Run the official **Windows x64 rustup installer** to install Rust and Cargo. In a new PowerShell window, install and verify the stable MSVC toolchain. [Rust installation](https://rust-lang.org/tools/install/)

   ```powershell
   rustup toolchain install stable-x86_64-pc-windows-msvc
   rustc +stable-x86_64-pc-windows-msvc -Vv
   cargo +stable-x86_64-pc-windows-msvc -V
   ```

3. Verify `node --version` and `npm.cmd --version`. Tauri uses Microsoft Edge WebView2 for its Windows frontend. Verify the runtime is present or follow the official prerequisites if it is missing. [Tauri prerequisites](https://v2.tauri.app/start/prerequisites/)
4. From a Visual Studio Developer PowerShell, run `where.exe cl`, `where.exe link`, and `where.exe rc`. These check the compiler, linker and Windows SDK resource compiler in the developer environment.

## M1 pre-scaffolding smoke test

Create a disposable project outside this repository using an ordinary PowerShell session. Choose a TypeScript template when prompted. After installing its dependencies, run the development build and then the standalone build. [Tauri project setup](https://v2.tauri.app/start/create-project/)

```powershell
npm.cmd create tauri-app@latest m1-tauri-smoke
Set-Location m1-tauri-smoke
npm.cmd install
npm.cmd run tauri dev
# Close the development window before building the standalone executable.
npm.cmd run tauri build -- --no-bundle
```

Open the executable reported by the build. The smoke test passes when a WebView window opens and renders local content from both builds without elevation. Record the tool versions, build outcomes and launch evidence before scaffolding the repository application.

## Develop the application

Run these commands from the repository root in PowerShell.

```powershell
npm.cmd ci
npm.cmd run tauri dev
```

Run the project checks and build the standalone Windows executable.

```powershell
npm.cmd run lint
npm.cmd run typecheck
npm.cmd run build
cargo fmt --manifest-path src-tauri/Cargo.toml --check
cargo clippy --locked --manifest-path src-tauri/Cargo.toml --all-targets -- -D warnings
cargo test --locked --manifest-path src-tauri/Cargo.toml
npm.cmd run tauri build -- --no-bundle
```

The Windows CI workflow runs the same checks. Its build job does not open a desktop window. Use the local WebView launch to verify the Dashboard, its navigation, and the backend connection in Settings.

## M2 process discovery and Game Library

The Dashboard discovers running Windows processes. Profile-matched processes appear as candidates with confidence and evidence; the searchable process list allows manual selection without a profile. Selection rechecks PID plus process creation time. It prepares an identity only: monitoring and launching begin in M3.

Game Library profiles are optional. Add, edit, view, and remove them in the Game Library screen. `manual` needs no executable; `direct_executable` and `configured_launcher` need an existing absolute `.exe` path. Arguments are stored as separate strings, one per line in the form, and are never executed through a shell. Launcher URIs remain unsupported until an approved URI policy is defined for M3. Auto Capture remains off.

Profiles live in `profiles.json` under Tauri's per-user local app data directory. The file has schema version 1. Mutations write a synced temporary file and replace the previous file. Malformed or unsupported data is preserved and reported as an error. Removing a profile only removes its JSON entry; it does not touch game files.

The Dashboard compatibility panel shows historical M1.1 findings for each capability, not live telemetry or a verdict for the selected process. See [M2 report](docs/M2_IMPLEMENTATION_REPORT.md) for the confidence rules, IPC boundary, test evidence, and remaining limitations.

## M2.1B visual shell

The current frontend uses a Figma-inspired horizontal header, warm cream semantic tokens, discovery-first Dashboard, optional Game Library profiles, and explicit empty/not-implemented states for Sessions. The redesign is implemented with the existing Vanilla TypeScript + Vite stack; no new font assets or UI framework are bundled. See [the redesign implementation report](docs/M2_1B_REDESIGN_IMPLEMENTATION_REPORT.md) and [the Figma analysis](docs/FIGMA_REDESIGN_PLAN.md). Monitoring, launching, and live telemetry remain gated to later milestones.
