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
| Builds are not signed | The pipeline is ready (#18, [signing](signing.md)), but it needs the owner's Apple and Windows certificates. Until then, macOS builds are ad-hoc signed and Windows builds are unsigned. |
| Grant-while-running path not re-tested | The fix is in [privacy](privacy.md). Needs a revoke and re-grant by the owner. |
| No live typing on Windows | CI cannot type. The hook, mapping and installer are checked, but sound on key press is not. |
| No sleep/wake run | See [performance](performance.md), deviation 2 |
| No real update from an older version | Both installs were 0.1.0. A true upgrade needs a second version, and the updater is evaluated in #18. |
| Uninstall keeps preferences | The NSIS uninstaller leaves `%APPDATA%\com.candidwonder.cwkbd01` unless the user ticks "delete app data". This is expected behaviour, but it should be documented in #17. |
| Launch at Login not toggled | It changes a system login item; it needs a manual check on both platforms. |

## Bugs found and fixed

| Bug | Found by | Fix |
|---|---|---|
| A grant made while the app was running needed a restart | macOS audit (#14) | Retry the event tap instead of the cached preflight |
| Development builds lost the Input Monitoring grant on rebuild | macOS audit (#14) | Sign local builds by bundle identifier |
| The app failed to start with no output device | Code review for the Windows job | Start silent; the watcher opens the device later |
| **Restart could lose the saved mute and level** | Windows CI: after a restart, `prefs.json` read `mute: false, level: 10` instead of the saved `mute: true, level: 4` | Restore sends several state updates at once, and each `invoke` is a separate request, so they can arrive out of order. Updates are now numbered, and the app drops older ones (`late_state_updates_are_dropped`). |

No reproducible bug is open.
