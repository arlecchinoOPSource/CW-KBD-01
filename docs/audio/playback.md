# Native playback

Issue [#6](https://github.com/arlecchinoOPSource/CW-KBD-01/issues/6). `desktop/src-tauri/src/audio.rs`. Measured on an Apple M5, macOS 26.5.1, December 18, 2026.

## Design

- **Output:** [cpal](https://crates.io/crates/cpal) 0.18 (Core Audio on macOS, WASAPI on Windows), 32-bit float. It asks for a 128-frame buffer and falls back to the device default when refused.
- **Preloading:** `Sample::load` decodes a 16-bit or float WAV once into mono `f32` in memory. Resampling to the device rate happens during playback by linear interpolation, so a device with a different rate needs no reload.
- **Queue:** `Engine::play` pushes a command onto a lock-free single-producer ring ([rtrb](https://crates.io/crates/rtrb)). The output callback never allocates, blocks or logs. Its only lock is a `try_lock` that fails only while a stream is being rebuilt, and then it outputs silence.
- **Voices:** 8 at once. A ninth press steals the oldest voice, which fades out over 64 frames (about 1.5 ms) instead of cutting.
- **Gain and mute:** volume 0–1 follows Terminal's squared curve. Gain and mute changes glide with a 5 ms time constant. A muted press is dropped, not started.
- **Clipping:** a soft limiter leaves everything below 0.8 untouched and keeps the sum at or below full scale, however many voices overlap.
- **Variants:** `Picker` chooses a variant other than the last one and adds Terminal's jitter (rate × 0.97–1.03, gain 0.85–1.0), as the [cartridge format](cartridge-format.md) specifies.
- **Device changes:**
  - cpal follows the system default output on both platforms and reports a reroute, which the engine counts.
  - If the device disappears with no replacement, a watcher thread reopens the output every 250 ms until one returns.
  - `Engine::set_device` moves output to a named device or back to the default, keeping the queue and the sounding voices.
- **Privacy:** nothing here receives or records which key was pressed. Commands carry only a sample, a gain and a rate.

Not yet wired into the app: key input is [#7](https://github.com/arlecchinoOPSource/CW-KBD-01/issues/7), the banks are [#8](https://github.com/arlecchinoOPSource/CW-KBD-01/issues/8), and the app does not open the output until those exist.

## Tests

`cargo test --lib` (also in CI on Windows) renders the mixer without a device:

| Test | Checks |
|---|---|
| Overlapping full-scale presses | 8 voices at full scale peak at or below 1.0 and above 0.95, no NaN |
| Limiter | Below 0.8 unchanged; any input stays within ±1.0 |
| Voice stealing | Never more than 8 sounding; stolen voices fade, no step over 0.01 per frame |
| Volume and mute | Knob 0.5 gives gain 0.25; mute glides from the current level and is silent within 50 ms |
| Muted presses | Counted but not started |
| Resampling | A 10 ms sample at 44.1 kHz lasts 480 frames at 48 kHz |
| Variants | Never the same variant twice in a row, all five used, jitter within range |
| WAV loading | Stereo 16-bit is downmixed to mono at the right level |

## Latency

`cargo run --release --example latency [-- "Device name"]` sends 500 presses of a silent 200 ms sample at random 10–60 ms intervals, so up to about 10 overlap and voices get stolen. Nothing is audible. For each press it records the wait in the queue until the output callback takes it, plus the delay the device reports from that callback to playback.

| Run | Device | Buffer | Queue wait p50 / p99 | Device delay | Total p50 / p95 / p99 / max | Over 20 ms |
|---|---|---|---|---|---|---|
| 1 | MacBook Air Speakers, 44.1 kHz | 128 | 1.21 / 2.86 ms | 5.26 ms | 6.47 / 8.01 / 8.12 / 8.16 ms | 0 of 500 |
| 2 | MacBook Air Speakers | 128 | 1.49 / 2.88 ms | 5.26 ms | 6.75 / 8.00 / 8.14 / 8.54 ms | 0 of 500 |
| 3 | Speakers → VG279QL1A (HDMI) → speakers | 128 | 1.30 / 2.82 ms | 5.26 ms; 16.50 ms on HDMI | 7.37 / 18.62 / 19.06 / 19.16 ms | 0 of 500 |

- Every press played (500 of 500) in every run, including through both device switches. Reopening took 145.5 ms to the HDMI display and 16.3 ms back to the speakers.
- The 20 ms target is met with margin on the built-in speakers. HDMI output adds 16.5 ms in the display's own reported delay, which leaves under 1 ms of headroom.
- Not included: the time from the key event to `Engine::play`, which belongs to input (#7), and any converter delay the device does not report. An acoustic loopback test would cover both once input exists.

## Not covered

- Windows latency and device switching were not run; CI compiles and runs the unit tests on Windows only.
- The system default device was not switched during a run, because that changes a system setting. cpal's reroute path is in place and counted, but untested here.
- No Bluetooth output was available. Bluetooth typically adds 100 ms or more, which no buffer setting can remove.
