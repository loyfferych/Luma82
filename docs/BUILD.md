# Building and packaging Luma 82

## Windows x64

Install Rust stable for the x64 MSVC target and the Visual Studio C++ x64 tools with a Windows SDK. The original build used Rust 1.100.1, MSVC 19.29 and the Windows 10 SDK. Cargo uses only the standard library. The native bridge requires cl.exe and rc.exe.

From the repository root in PowerShell, run the following commands.

```powershell
.\build.cmd
.\tools\package.ps1 -Tag v1.1.0
```

The build script locates Visual Studio using vswhere. If automatic detection fails, run it in the x64 Native Tools Command Prompt. The build runs tests first. The resulting executable is `target\release\Luma82.exe`. Packaging writes a standalone executable, a ZIP with both guides and SHA256SUMS.txt under `dist\v1.1.0`. It includes only the explicitly named files.

Compare the executable with the checksum in the same release.

```powershell
Get-FileHash .\dist\v1.1.0\Luma82.exe -Algorithm SHA256
```

Hashes of independently compiled builds can differ. The app is unsigned.

## Documentation images

The screenshots and GIF use generated examples. In an x64 developer PowerShell with FFmpeg on PATH, run `.\tools\gallery.ps1`. The script selects the single offline renderer by its exact test name. It produces PNGs under `target\gallery` and places the finished files in `docs\images`. The GIF combines the two UI views for the same synthetic frame. It has no recorded audio or footage of the physical device.

**Do not run the entire ignored test suite on a connected keyboard.** The separate hardware test changes lighting on the supported device and ends at maximum static brightness.

## Release checklist

1. Review distribution rights for the source, resources and binaries. See [NOTICE](../NOTICE.md).
2. Match Cargo.toml, Cargo.lock, native/luma.rc, the version text in src/ui.rs and the release notes. Regenerate images when the UI changes.
3. Build from a clean checkout, check the hashes and verify the portable ZIP on Windows. Do not include LumaData, device paths or personal profile exports.
4. Push a version tag matching Cargo.toml, such as `v1.1.0`. The Windows workflow builds the tagged source and creates a **draft pre-release** with three assets. A branch push only builds, tests and packages locally on the runner.
5. Review the draft, its assets and compatibility statement before publishing. The workflow never publishes a release automatically. If Actions is disabled, use the local files and release notes to create the draft manually.

The release job needs permission to write repository contents. Pull requests use the read-only verification job.
