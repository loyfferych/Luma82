<div align="center">

# Luma 82

**Make the white backlight on your wired AJAZZ AK820 follow the beat.**

**[Download Luma 82 v1.1.0 for Windows x64 (ZIP)](https://github.com/loyfferych/Luma82/releases/download/v1.1.0/Luma82-1.1.0-windows-x64.zip)** · [Pre-release notes and files](https://github.com/loyfferych/Luma82/releases/tag/v1.1.0)

[Get started](#get-started) · [Check your keyboard](#compatibility) · [Screenshots](#screenshots) · [Build](#build-from-source) · [По-русски](README.ru.md)

<img src="docs/images/music.gif" width="928" alt="The Double beat preset pulses twice per beat. The keyboard preview, input bands and six seconds of output move together.">

<sub>Eight-second preview at 120 BPM. The animation combines Luma’s Music and Lighting views using the built-in test signal. The keyboard model shows overall intensity. The LEDs on the physical board are white.</sub>

</div>

Luma 82 is an unofficial, portable Windows app for the **AK820 Wired White Backlit**. Pick a lighting pattern, tune its response to system audio, or switch profiles when a game opens. Luma runs in the tray, works offline and has no firmware updater.

## Get started

1. Download **[Luma82-1.1.0-windows-x64.zip](https://github.com/loyfferych/Luma82/releases/download/v1.1.0/Luma82-1.1.0-windows-x64.zip)** and extract it to a writable folder. You can also run the [standalone executable](https://github.com/loyfferych/Luma82/releases/download/v1.1.0/Luma82.exe).
2. Connect one [supported keyboard](#compatibility), close other keyboard utilities and launch **Luma82.exe**. Select **RU / en** in the top bar for English. The app starts in Russian on a fresh profile.
3. Choose **Music → Test 8 s** to compare the two patterns without sound. Each gets four seconds.
4. Play a song on your default Windows output and select **Music → Punch → Start**. Raise **Minimum level** if the board goes too dark between hits.

To update, quit Luma from the tray, back up the **LumaData** folder and replace the executable in its existing folder. The release is unsigned. Check the SHA-256 hash against [SHA256SUMS.txt](https://github.com/loyfferych/Luma82/releases/download/v1.1.0/SHA256SUMS.txt) or [build locally](#build-from-source).

## Compatibility

| Tested on a physical unit | Value |
| --- | --- |
| Keyboard | AJAZZ AK820 · wired USB · white backlight · red switches |
| USB hardware ID | `VID_1A2C&PID_9605&REV_0116` |
| Manufacturer and product strings | SEMICO · USB Gaming Keyboard |
| HID collection | Usage page `FF01`, usage `0001`, report ID `07` |
| Windows | Windows 10 version 1803 or later, or Windows 11 · x64 |

**0116 is the USB device revision.** The PCB revision is unknown. To check yours, open **Device Manager → Human Interface Devices**, find the keyboard’s vendor interface and choose **Properties → Details → Hardware Ids**. Luma also checks the report layout and version response before sending commands.

Hardware control is limited to the tested interface. Other revisions, including `1A2C:6E81`, and the Pro, Max, wireless and RGB variants have no verified support. If Luma cannot identify a single matching device, it stays in preview mode. Reconnect one keyboard and try **Settings → Rescan USB**.

## Music

| Start with | What you will see | Pattern |
| --- | --- | --- |
| **Punch** | A bright attack followed by a deep fade | 01 |
| **Swell** | A slow wave that keeps a soft background | 02 |
| **Double beat** | A second, quieter pulse after each hit | Mix |

Choose **Bass**, **Pulse**, **Wave**, **Spectrum**, **Echo** or **Tide** to fine-tune the response. Mix switches between the two onboard patterns after a run of eight hits, at least 3.8 seconds apart. The board receives one pattern number and one level from 0 to 255. Its controller decides which LEDs light up. Per-key music frames are unavailable on this interface.

The lower bars show the input spectrum. The upper trace shows the past six seconds of command levels, with dots marking detected beats. A connected session reports successful Windows HID transfers. Physical brightness cannot be read back. The target update interval is 36 ms, and the sender drops stale frames.

## Screenshots

[![Dark theme showing the AK820 layout, Wave effect and brightness and speed sliders](docs/images/lighting.png)](docs/images/lighting.png)

| [Music · Double beat](docs/images/music.png) | [Local key heatmap](docs/images/tester.png) |
| :---: | :---: |
| [![Music test with two patterns](docs/images/music.png)](docs/images/music.png) | [![Key tester with sample press counts](docs/images/tester.png)](docs/images/tester.png) |
| **[Keys and dial](docs/images/keys.png)** | **[Macro timing](docs/images/macros.png)** |
| [![Light theme and key assignment panel](docs/images/keys.png)](docs/images/keys.png) | [![A sample double tap in the macro editor](docs/images/macros.png)](docs/images/macros.png) |

<details>
<summary>Automation, night schedule and curve editor</summary>

![Automation screen](docs/images/automation.png)

</details>

Screenshots use Luma’s offline renderer with sample data. Select an image for the full-size view.

## What runs where

- **On the keyboard** you can select 19 lighting effects and adjust brightness and speed where supported.
- **While Luma is running** you can use audio sync, a 12-point brightness curve, a night schedule, an idle timer, CPU load and optional Core Temp readings. Match an executable such as `cs2.exe` to a profile. Automatic switching leaves onboard key assignments alone.
- **Inside Windows** the dial overrides and Windows-key lock can affect matching inputs from other keyboards too. The tester sees 81 keys. The controller handles Fn internally.

> [!WARNING]
> **Write keys** replaces all onboard bindings and macros. **Factory reset** erases onboard settings. These operations were excluded from physical testing. Luma can back up its local profiles, but cannot read back existing onboard assignments. Avoid either operation if you need to preserve them.

## Privacy

Audio stays in memory. WASAPI loopback reads the default playback device. Luma does not use a microphone or send telemetry. Optional statistics store per-key totals locally without typed text, timestamps or a key history. Macro recording deliberately stores ordered events and delays while recording is active. **Keep profiles, backups and LumaData private.**

## Build from source

Use Rust stable for `x86_64-pc-windows-msvc`, the Visual Studio C++ x64 build tools and a Windows SDK. The Rust executable links a small C++17 layer for Win32, GDI+, HID and WASAPI. Cargo has no external crate dependencies.

```powershell
.\build.cmd
```

This runs the offline tests and builds `target\release\Luma82.exe`. No keyboard is required. The hardware test and documentation renderer are opt-in. See the [build and release guide](docs/BUILD.md) for packaging and screenshot generation.

**Project notes** · [User guide](docs/QUICKSTART.md) · [Hardware and test results](docs/HARDWARE.md) · [Technical report in Russian](TECHNICAL.md) · [Release notes](release-notes/v1.1.0.md) · [Credits and licensing](NOTICE.md)

Created by **[loyffer](https://github.com/loyfferych)**. This independent project is unaffiliated with AJAZZ.
