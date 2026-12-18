# 11.3 Release candidate qualification

Issue [#16](https://github.com/arlecchinoOPSource/CW-KBD-01/issues/16). Version 0.1.0.

## macOS (local, Apple M5, macOS 26.5.1)

| Check | Result |
|---|---|
| Install | DMG 11.3 MB. Mounted, app copied out and launched from the copy. |
| Restart | Quit from the tray and relaunched: cartridge, mute and window position restored (#11) |
| Update retention | Rebuilt app over the old one: `prefs.json` and window state kept. Input Monitoring kept when signed by identifier (see [privacy](privacy.md)). |
| Failure: corrupt preferences | `{not json` in `prefs.json`: the app started on factory state; the file is replaced on the next change |
| Failure: permission revoked | Status `Denied`, silent, no crash. It recovers once the permission is granted again. |
| Failure: no output device | **Bug found and fixed:** the app used to fail at launch. Now it starts silent, and the watcher opens output once a device appears. |

## Windows (CI, windows-latest)

The `desktop` job runs the new step "Install, restart, reinstall and recover (Windows)" on every pull request. The runner has no audio device, so the step also covers the no-device fix. The step:
1. builds the NSIS installer and installs it silently (per user);
2. launches the app and requires it to stay up for 20 s;
3. writes saved preferences and relaunches;
4. reinstalls over the top and requires the preferences to be unchanged;
5. corrupts the preferences and relaunches;
6. uninstalls silently and requires the program files to be gone.

## Unresolved risks before sign-off

| Risk | Notes |
|---|---|
| Builds are not signed | macOS builds are ad-hoc signed; Windows builds are unsigned (SmartScreen warns). Covered by #18. |
| Grant-while-running path not re-tested | The fix is in [privacy](privacy.md). Needs a revoke and re-grant by the owner. |
| No live typing on Windows | CI cannot type. The hook, mapping and installer are checked, but sound on key press is not. |
| No sleep/wake run | See [performance](performance.md), deviation 2 |
| No real update from an older version | Both installs were 0.1.0. A true upgrade needs a second version, and the updater is evaluated in #18. |
| Uninstall keeps preferences | The NSIS uninstaller leaves `%APPDATA%\com.candidwonder.cwkbd01` unless the user ticks "delete app data". This is expected behaviour, but it should be documented in #17. |
| Launch at Login not toggled | It changes a system login item; it needs a manual check on both platforms. |

No reproducible bug is open: the three found here are fixed in this PR series (permission refresh, grants lost on rebuild, no audio device at launch).
