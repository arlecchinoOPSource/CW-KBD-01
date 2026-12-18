# 9 Device integration

How the 3D device's controls, display and preferences connect to the native app. Issues [#9](https://github.com/arlecchinoOPSource/CW-KBD-01/issues/9), [#10](https://github.com/arlecchinoOPSource/CW-KBD-01/issues/10) and [#11](https://github.com/arlecchinoOPSource/CW-KBD-01/issues/11).

## 9.1 Controls and audio state

There is one state model, and the viewer owns it: `on`, `mute`, `vol` (dial steps 0–16) and `active` (seated cartridge). The dial, the Mute, Power, Preview and Eject buttons, Previous/Next (transport), the cartridge buttons and the keyboard-accessible controls all change it through the same functions (`hit`, `swap`, `level`). Whenever the state settles, the viewer sends it to the app as `State { slot, power, mute, level }` (`desktop/src-tauri/src/lib.rs`). The app clamps it and applies it to the engine:
- `level` sets the volume, on the engine's squared curve;
- mute or standby silences output;
- `slot` picks the cartridge.

- **Switching at seating.** When a swap starts, `slot` goes to empty, so keys are silent while the cartridge is out. The new cartridge sounds only once it is seated, at the end of the animation.
- **Interrupted swaps.** Animation frames stop while the window is hidden. If the window hides mid-swap, the swap jumps to its end at once, so typing in other apps is never left silent behind a hidden window.
- **Empty dock.** If a cartridge failed to load, its slot is empty: no sound, the display shows the empty screen, and the label reads "Empty".
- **Preview** plays one key sound from the seated cartridge.
- **Standby** (power off) is silent.

Evidence, from the browser with a mocked app, then the real app (below):

| Action | State sent |
|---|---|
| Mute, Mute | `mute: true`, then `mute: false` |
| Preview | `preview`, then the unchanged state |
| Swap to Mint | `slot: null` mid-swap, then `slot: 2` once seated |
| Swap to a cartridge that did not load | `slot: null` and "Velvet / Empty" |
| Power | `power: false` |
| Window hidden mid-swap (`finish()`) | Swap completes at once with `slot: 2`; the stale animation frame does not run the swap twice |

`state_from_the_renderer_is_clamped` checks that a bad slot or level from the renderer cannot reach the engine.

## 9.2 Display and lamp

The display already had a screen for each state, which `idle()` picks:
- `cartN0`: the seated cartridge;
- `gainN`: while the dial turns;
- `mute`;
- `off`: standby;
- `empty`: an empty dock.

The lamp is lit only when the device is on, unmuted and has a cartridge. If macOS Input Monitoring is not allowed, the header reads "Allow Input Monitoring" until it is. The app sends an `input` event when the status changes.

Playback activity drives the display:
- **Throttled at the source.** A native thread checks every 100 ms whether anything played. If so, it sends one empty `activity` event. The renderer therefore gets at most 10 events a second and never a count, a key group or keystroke timing finer than 100 ms.
- **The display steps** through the cartridge's three activity frames on each event, then settles 400 ms after the last. These are display-only frames, with no shadow pass.
- **Skipped while hidden.** The feed sends nothing while the window is hidden or minimised. The viewer also ignores activity while the page is hidden, during an animation, when off, muted or empty, and under reduced motion.

## 9.3 Preferences and tray

- **Preferences** (`prefs.json` in the app's config folder) hold cartridge, dial level, power and mute.
  - Saved within 100 ms of a change, and on quit.
  - Written to a temporary file and renamed into place, so a crash mid-write keeps the old file.
  - On load, a missing, corrupt or out-of-range file falls back to factory or clamped values.
  - An empty dock is never saved: a quit mid-swap restores the last seated cartridge.
  - The viewer restores the saved cartridge without animating.
- **Window position and size** use the official `tauri-plugin-window-state`. It restores a position only if a connected monitor still contains it, so a window saved on a monitor that has since been unplugged opens on screen.
- **Tray**: Show CW-KBD-01, Launch at Login (a checkbox, via `tauri-plugin-autostart`), Quit CW-KBD-01.
  - Closing the window hides it, and typing keeps sounding.
  - On macOS, clicking the Dock icon shows the window again.
  - Launched at login, the app starts hidden in the tray (`--hidden`).

Live test on macOS 26.5.1 (release build):

| Step | Result |
|---|---|
| First launch | Header reads "Allow Input Monitoring" (#10). |
| Seat Mint, press Mute | `prefs.json` = `{"slot":2,"power":true,"mute":true,"level":10}` |
| Move window, close it | Window hidden, process still running, tray menu present |
| Tray → Quit | Process exits |
| Relaunch | Mint seated, muted, window at the moved position |
| Unmute, seat Terminal, Cmd-Q | `prefs.json` = factory values, written on quit |

`preferences_round_trip_and_survive_bad_files` covers a missing file, a nested new folder, a corrupt file, out-of-range values, a saved empty dock, and that the temporary file is renamed away.

Not tested:
- Launch at Login was not toggled, because it changes a system login item.
- Background playback of real typing (Input Monitoring not granted).
- The tray, preferences and window state on Windows, beyond CI compiling them.
