# CW-KBD-01 user guide

CW-KBD-01 plays a keyboard sound each time you press a key, in any app. It sits in the tray (Windows) or menu bar (macOS) and works with its window closed.

## Install

**macOS 13 or later.** Open the `.dmg` and drag CW-KBD-01 to Applications. Open it from Applications.

**Windows 10 or 11.** Run `CW-KBD-01_<version>_x64-setup.exe`. It installs for your user only and needs no administrator rights.

Each release lists a SHA-256 checksum for every download. To check a download before you open it:

```sh
shasum -a 256 CW-KBD-01_*.dmg                 # macOS
```

```powershell
Get-FileHash .\CW-KBD-01_*-setup.exe          # Windows (PowerShell)
```

The result must match the release's `SHA256SUMS-macOS.txt` or `SHA256SUMS-Windows.txt`.

## First start on macOS: Input Monitoring

macOS asks for **Input Monitoring** the first time. Without it the app stays silent.

1. Open System Settings → Privacy & Security → Input Monitoring.
2. Turn on CW-KBD-01.
3. Go back to the app. It starts playing within a second; there is no need to restart it.

Windows needs no permission.

## Using it

- **Cartridges.** Terminal, Mint and Velvet. Click one below the device, or use the device's Previous and Next buttons.
- **Volume.** Turn the dial.
- **Mute** silences the app without changing the volume. **Preview** (the red button) plays the current cartridge.
- **Power** turns all sound off and on.
- **Closing the window** keeps the app running in the tray. Use **Show CW-KBD-01** to bring it back and **Quit CW-KBD-01** to stop it.
- **Launch at Login** in the tray menu starts the app hidden when you sign in.

The app remembers your cartridge, volume, mute, power and window position.

## Privacy

CW-KBD-01 listens to your keyboard only to play a sound. Each key press becomes one of six kinds (letter, space, enter, backspace, modifier, other), and the key itself is forgotten at once. Nothing you type is stored, logged or sent anywhere: the app makes no network connections. It saves only your cartridge, volume, power, mute and window position.

macOS Secure Input silences playback where enabled. Windows password fields can still produce sounds. You can remove Input Monitoring at any time in System Settings. The audit behind these statements is in [release/privacy.md](release/privacy.md).

## Troubleshooting

| Problem | Fix |
|---|---|
| No sound on macOS | Check Input Monitoring (above). If CW-KBD-01 is listed but off, turn it on. If it is on but still silent, remove it with **−**, quit the app, open it again and allow it once more. |
| No sound while typing a password | Expected on macOS: secure fields are hidden from all apps. |
| No sound anywhere | Check that the device is powered on (the screen is lit), not muted, and that the volume dial is up. Check the system output device and its volume. |
| Sound stops after unplugging headphones or a display | The app moves to the new default output within about a second. If it does not, quit and reopen it. |
| Sound lags | Wired speakers and the built-in output are fastest. Bluetooth and HDMI add their own delay. |
| Settings did not stick | Settings save within a second of a change. A damaged settings file is ignored and replaced; it is at `~/Library/Application Support/com.candidwonder.cwkbd01/prefs.json` (macOS) or `%APPDATA%\com.candidwonder.cwkbd01\prefs.json` (Windows). |
| Windows warns about an unknown publisher | Releases are not code-signed yet. Check the checksum (above), then choose **More info → Run anyway**. |
| macOS says the app cannot be opened | Releases are not notarized yet. Check the checksum, then right-click the app, choose **Open** and confirm. |

## Uninstall

**macOS.** Quit the app and move it to the Bin. To remove its settings too, delete `~/Library/Application Support/com.candidwonder.cwkbd01`.

**Windows.** Settings → Apps → CW-KBD-01 → Uninstall. Tick **Delete the application data** to remove the settings as well.

## Credits and licenses

CW-KBD-01 is MIT licensed. **About CW-KBD-01** in the tray menu shows the sound credits:
- **Mint:** Clicky by eklee and qubodup, CC BY 3.0, trimmed and levelled.
- **Terminal and Velvet:** Thock by unicaegames, CC0 1.0. Velvet is a slowed, filtered version.

Each cartridge's license file ships inside it (`sounds/*/LICENSES`). The licenses of the libraries the app uses are in `THIRD-PARTY-NOTICES.txt` inside the app. On macOS it is in `CW-KBD-01.app/Contents/Resources`; on Windows it is in the install folder.

Report problems in the repository's issues. Report security problems privately as described in [SECURITY.md](../SECURITY.md).
