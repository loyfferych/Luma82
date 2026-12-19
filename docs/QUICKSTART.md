# Luma 82 for Windows x64

Use this portable utility with the wired, white-backlit AJAZZ AK820 reporting VID 1A2C, PID 9605 and USB revision 0116. Other devices can preview the interface. Luma never updates firmware.

## First run

1. Extract the folder to a writable location. Close other keyboard utilities and start Luma82.exe. Use the RU / en button for English. Use the adjacent button to switch themes.
2. Check the lower left of the window. If it says Disconnected, try Settings → Rescan USB. Only connect one matching board at a time.
3. Choose Music → Test 8 s. The two built-in patterns each play for four seconds using a silent 120 BPM test. The app will resume a previously active music session afterwards.
4. Play audio, choose Music → Punch → Start and adjust the minimum level for the desired contrast. Choose Swell for a softer response or Double beat for a second pulse. Stop restores the profile’s onboard effect.

If the frequency bars stay flat, check the default Windows playback device. Exclusive or protected streams may be unavailable. One level controls each of two hardware patterns. The bars represent input audio and the trace represents the control signal. The board cannot report individual LED brightness.

## Lighting and profiles

Select an effect in Lighting. Sliders apply on release. Static has no speed control. Automation offers a 12-point brightness curve, idle timeout, night schedule, CPU load and optional Core Temp data. A timeout of zero disables idle blanking. To trigger a brief notification, run `Luma82.exe --notify` while Luma is open.

In Profiles, assign a process filename such as `cs2.exe`. Enable automatic switching. The first matching rule applies lighting, music settings, Windows-key lock and dial overrides. Start music separately. Manual key writes stay separate from profile changes. Export JSON before importing another configuration.

## Key assignments

Pick a source key, select a target and choose Assign. For a macro, add a sequence in Macros, record while the window has focus or add press/release pairs. Each press needs a release. Up to 30 actions and 255 repeats fit in one sequence. The controller rounds delays. Return to Keys to assign your sequence.

**Write keys replaces all onboard assignments. Factory reset clears onboard settings.** Neither was tested on a physical device. Existing keyboard memory cannot be read back. A local backup only contains Luma data. Do not disconnect during a write. The limits are 12 direct remaps and 12 shared shortcut and macro slots.

Windows-key blocking and dial overrides can affect equivalent inputs on other keyboards. The key tester sees 81 keys. Fn stays internal to the controller.

## Local data and updates

Statistics are optional and only store key counts. Audio stays in memory. Macro recording saves key events and timing, so never record secrets. Profiles and backups can contain macros and executable names. Do not share LumaData in public issues.

Closing the window hides it when the tray is available. Right-click the tray icon to quit. Without a tray, closing exits. Disable startup in Settings before moving the folder. To update, quit the app, back up LumaData and replace Luma82.exe. The executable is unsigned.

See README.ru.md for the Russian guide and TECHNICAL.md for the detailed test report.
