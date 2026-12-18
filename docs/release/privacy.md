# 11.1 Offline and keyboard privacy audit

Issue [#14](https://github.com/arlecchinoOPSource/CW-KBD-01/issues/14). Release build on macOS 26.5.1 (Apple M5), 2026-12-18, with Input Monitoring granted to CW-KBD-01.

## Method

Synthetic input went into a scratch TextEdit document while CW-KBD-01 ran in the background:
- a marker line, `zqxjv privacy 7731 marker`;
- 1,000 single key presses.

The app ran with `CW_DIAG=1`, an opt-in diagnostic that prints, once a second:
- how many sounds played;
- the input status;
- latency percentiles.

It never prints keys, groups or the timing of single events.

## Findings

| Area | Check | Result |
|---|---|---|
| Storage | Every file the app wrote during the run, under `~/Library` (Application Support, Caches, WebKit, Preferences) | Only `prefs.json` (4 state values), `.window-state.json`, the app's preferences plist and WebKit's own site databases. The marker appears in none of them. |
| IPC | What reaches the renderer (code review of `lib.rs`, `input.rs`, `main.ts`) | Two events: `activity`, which is empty and at most every 100 ms, and `input`, the status name. Commands receive only `State`. Key codes stay on the hook thread, and the `nothing_leaves_input_but_group_and_edge` test enforces it. |
| Logs | App stdout and stderr; the unified log for `cw-kbd-01` over the run; the whole unified log, searched for the marker | stdout held only diagnostic counts; stderr was empty; there were 0 unified-log lines from the app; the marker appeared 0 times. |
| Network | `lsof -i` for the app and its WebKit processes | No sockets. The CSP (`connect-src 'self' ipc:`) also blocks any network request from the page. |
| Protected fields | Secure event input turned on (as a password field does) for 20 s, with 10 presses meanwhile | Status `Protected`, and 0 of the 10 presses sounded. Status returned to `Listening` when secure input ended. |
| Revoked permission | Grant removed, then restored | Status `Denied` with no events while revoked. **Bug found and fixed:** see below. |

## Fixed in this PR

**A grant made while the app was running needed a restart.** `CGPreflightListenEventAccess` caches its first answer for the life of the process. The input thread now tries to create the event tap every second instead, and creation checks permission afresh.
- The build kept its grant across a rebuild and reported `Listening` at once.
- The exact grant-while-running path is **not re-tested**: that needs the owner to revoke and re-grant again.

**Development builds lost the grant on every rebuild.** macOS ties an ad-hoc signature's grant to the build's hash. To keep it, sign local builds by bundle identifier:

```sh
codesign -f -s - -r='designated => identifier "com.candidwonder.cwkbd01"' src-tauri/target/release/bundle/macos/CW-KBD-01.app
```

Release builds get a real signing identity in #18.

## Synthetic typing caveat

Typing a whole string at once produced 2 sounds for 26 characters. The typing tool posts every character with keycode 0 and overlapping down/up events, which the repeat filter drops. Discrete presses sounded every time (1,000 of 1,000 on discrete keys), and one physical keyboard cannot produce overlapping presses of the same key.

## Privacy notes for users

The README and the About view (#17) can use this text as is:

> CW-KBD-01 listens to your keyboard only to play a sound. Each key press becomes one of six kinds (letter, space, enter, backspace, modifier, other) and the key itself is forgotten at once. Nothing you type is stored, logged or sent anywhere: the app makes no network connections. It saves only your cartridge, volume, power, mute and window position. Password fields on macOS are silent, because the system withholds them. On macOS the app needs Input Monitoring permission, which you can remove at any time in System Settings → Privacy & Security → Input Monitoring.
