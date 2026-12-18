# 8.3 Keyboard input

Issue [#7](https://github.com/arlecchinoOPSource/CW-KBD-01/issues/7). How CW-KBD-01 hears typing in any app without learning what is typed. The code is in `desktop/src-tauri/src/input.rs`.

## Design

| | macOS | Windows |
|---|---|---|
| Mechanism | Listen-only Quartz event tap (session level) | Low-level keyboard hook (`WH_KEYBOARD_LL`) |
| Permission | Input Monitoring. The app asks once at launch, through the system prompt. | None |
| Until permission is granted | Status `Denied`. The app checks once a second and starts by itself when access is allowed. | Not applicable |
| Password fields | The system withholds keys while secure input is on. Status shows `Protected`. | Keys from the secure desktop (sign-in, UAC) and from elevated windows never reach the hook. |
| Typed by software | Delivered like other keys | Skipped (`LLKHF_INJECTED`): remote tools and password-manager auto-type make no sound |
| Auto-repeat | Dropped (repeat flag, and held-key check) | Dropped (held-key check) |
| Runs on | Its own thread with a run loop; works while the app is in the background | Its own thread with a message loop; works while the app is in the background |

Every event is reduced on the hook's thread to a group (`key`, `space`, `enter`, `backspace`, `modifier`, `other`, as in the [cartridge format](cartridge-format.md)) and an edge (press or release). The key code is then dropped. The only state kept is one bit per key that is held right now, which is how repeats and stray releases are dropped. A bit clears when its key is released.

The group goes straight to the playback engine (#6) through the cartridge in the slot (#8). Nothing goes to the renderer, and the module has no logging. Controls (#9) and the display (#10) will get playback activity, not key events.

## Privacy checks

- `nothing_leaves_input_but_group_and_edge` fails the build if `input.rs` ever prints, logs, formats strings or emits events to the renderer.
- The public API is `start(Fn(Group, Edge))`, `status()` and `request_access()`. No key code or character crosses it.
- `examples/input.rs` is a diagnostic probe. It prints only the status and the press and release counts per group.

## Tests

Run with `cargo test --lib`, on macOS locally and on Windows in CI. Each platform runs its own mapping test.

| Test | What it covers |
|---|---|
| `auto_repeat_and_stray_releases_are_dropped` | A held key sounds once; 30 repeats are silent; a release without a press is dropped; a key sounds again after release; only held keys are kept. |
| `every_key_code_maps_to_one_group_or_none` | All six groups are reachable; letters, digits and punctuation map to `key`. |
| `mac_codes` / `windows_codes` | Spot checks: letters, keypad, Enter and keypad Enter, Backspace and Delete, Shift, Command/Windows, Caps Lock, Fn, Tab, Escape, arrows, F1, media keys (Windows), mouse buttons excluded. |
| `nothing_leaves_input_but_group_and_edge` | See above. |

On this Mac (macOS 26.5.1, Apple M5), the probe ran as a separate app with Input Monitoring not granted. It reported `Denied`, received nothing and did not crash.

## Not covered yet

- **Live typing on macOS.** Typing in other apps, holding a key, and secure input were not tested live, because the owner chose not to grant Input Monitoring to the test probe. To run it, allow "CW-KBD-01 Input Probe" (or the app) in System Settings → Privacy & Security → Input Monitoring, then run the probe and type elsewhere.
- **Live typing on Windows.** CI compiles the hook and runs its tests but does not type.
- **Password fields on Windows.** Windows has no secure-input signal for ordinary apps, so their password fields sound like other keys. Only the group is used, and nothing is kept, so the sound reveals no more than a physical keyboard's.
- **Input status in the UI.** `status()` is ready for the controls (#9) to show "allow Input Monitoring" or "protected".
