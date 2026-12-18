# 11.2 Memory, latency and endurance

Issue [#15](https://github.com/arlecchinoOPSource/CW-KBD-01/issues/15). Release build on macOS 26.5.1 (MacBook Air, Apple M5), 2026-12-18, output on the MacBook Air speakers (44.1 kHz, buffer 128). Latency comes from the app's own `CW_DIAG` counters; memory and CPU from `ps`.

| Target | Measured | Status |
|---|---|---|
| Startup under 2 s | Launch to window: 0.33 s and 0.37 s; 2.37 s on the first launch after re-signing. The device is ready about 0.55 s after the window opens (#4). | Met, except the first launch after a new signature (deviation 1) |
| Idle RAM under 150 MB | 82.8 MB idle, 95.6 MB after 1,000 presses. This totals the app (44.5 MB), WebContent, GPU and Networking processes. | Met |
| Idle CPU under 1 % | 0.67 % app; WebContent and GPU 0 % (30 s window) | Met |
| 60 FPS active | 59.2 FPS median while the device animates (#4, wkbench) | Met |
| Latency under 20 ms | 629 real key presses: p50 6.74 ms, p99 8.13 ms, max 8.17 ms, 0 over 20 ms | Met |

## Endurance and states

| Test | Result |
|---|---|
| Sustained typing: 400 presses in 19 s, window visible | 400 of 400 played. CPU during typing: app 2.1 %, WebContent 2.4 %, GPU 1.2 %. |
| Minimized: 200 presses | 200 of 200 played; WebContent and GPU 0 % CPU, so no visual work while hidden. App 0.78 %. |
| Close to tray, quit, relaunch | Covered in #11; state and position restored |
| Audio hotplug | Live switching between the speakers and HDMI (#6): 500 of 500 presses played; reopen took 145 ms to HDMI and 16 ms back; p99 19.1 ms on HDMI |
| No output device at launch | Was fatal; now fixed in #16, where the app starts silent and opens the device when one appears |

## Deviations

1. **The first launch after a new signature took 2.37 s.** macOS checks the new code signature once. Later launches took 0.33–0.37 s. Signed release builds (#18) should be re-measured.
2. **Sleep and wake were not tested.** Putting the Mac to sleep was not approved for this run. Steps to run it:
   - start the app with `CW_DIAG=1`;
   - type, then `pmset sleepnow`;
   - wake the Mac and type again;
   - expect `played` to rise and `reroutes` to stay low.
3. **Endurance was 1,000 presses over a few minutes, not hours.** A long soak with `CW_DIAG` is left for the release candidate (#16).
4. **The HDMI output is close to the target.** Its p99 of 19.1 ms is mostly the display's own 16.5 ms delay, which the app cannot remove.
5. **Windows was not measured.** CI has no audio device; see #16.
