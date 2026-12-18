# 8.4 Sound banks

Issue [#8](https://github.com/arlecchinoOPSource/CW-KBD-01/issues/8). The three bundled cartridges, built from the samples approved in the [inventory](inventory.md) and packaged in the [cartridge format](cartridge-format.md).

## Assignment

The owner approved this assignment on 2026-12-18.

| Slot | Cartridge | Source pack | Licence | Key variants | Groups with their own sample |
|---|---|---|---|---|---|
| 1 | Terminal | Thock (unicaegames) | CC0 1.0 | 8 | space, enter, backspace |
| 2 | Mint | Clicky (eklee, qubodup) | CC BY 3.0 | 5 | space, enter, backspace |
| 3 | Velvet | Thock, darker and softer | CC0 1.0 (derivative) | 8 | space, enter, backspace |

Velvet is the Thock recording made softer:
- played 8 % slower;
- low-passed at 2.2 kHz, 12 dB per octave;
- 1 ms fade-in, 12 ms fade-out;
- peak −6 dBFS, with the filter's lead-in trimmed to 0.5 ms.

No pack has release or modifier samples yet. Releases are therefore silent. Modifiers stay silent by design. Other keys (arrows, function keys) use the key sound.

Mint's attribution is in its `cartridge.json`, and the CC BY 3.0 notice is copied next to it in `LICENSES/`. The About view must show that attribution (#17).

## Building

`desktop/src-tauri/sounds/build.py` makes all three banks from a checkout of Arlecchino's Terminal Journal, using only the Python standard library:

```sh
python3 desktop/src-tauri/sounds/build.py /path/to/Arlecchino-s-Terminal-Journal
```

The build is deterministic: two runs produce identical files. Each sample gets a SHA-256 in its manifest, and the app refuses a cartridge whose files do not match. The banks are bundled as app resources (`tauri.conf.json`, `bundle.resources`); the build script is not.

## Loudness

Loudness is the RMS of the loudest 30 ms of each key sample, averaged over the cartridge's key variants. Each cartridge's `gain_db` only cuts, bringing it down to the quietest one.

| Cartridge | Raw key loudness | `gain_db` | After gain |
|---|---|---|---|
| Terminal | −23.3 dB | −1.3 | −24.6 dB |
| Mint | −24.6 dB | 0.0 | −24.6 dB |
| Velvet | −21.3 dB | −3.3 | −24.6 dB |

The `cartridges_are_within_one_db_of_each_other` unit test recomputes this from the shipped files. It fails if the cartridges drift more than 1 dB apart.

## Checks

These run with `cargo test --lib` on macOS and in CI on Windows:

| Test | What it covers |
|---|---|
| `three_bundled_cartridges_load_in_slot_order` | All three pass every format rule: hashes, 16-bit mono, length, peak, onset within 2 ms, notices. Variant counts and Mint's attribution are checked. |
| `groups_fall_back_as_specified` | Space, enter, backspace and other keys always sound. Modifiers and releases are silent. |
| `key_variants_never_repeat_back_to_back` | 500 presses per cartridge: no sample twice in a row; jitter stays within ±3 % rate and the cartridge gain. |
| `cartridges_are_within_one_db_of_each_other` | Loudness balance. |
| `rapid_typing_stays_clean` | 20 s at 12 keys a second, all groups mixed, rendered through the real mixer: no clipping, no invalid samples, still audible. |
| `bad_cartridges_are_refused` | Wrong format, wrong hash, unknown group, a path outside the cartridge, positive gain, no key group, and a too-long release are all refused. |

`examples/audition.rs` plays the same phrase on every cartridge. The phrase has steady typing, a burst at about 22 keys a second, two backspaces, a Shift, Enter and an arrow key.

```sh
cargo run --release --example audition -- <out dir>   # writes terminal.wav, mint.wav, velvet.wav
cargo run --release --example audition -- --play      # plays on the default output
```

The rendered peaks are −7.4 (Terminal), −6.2 (Mint) and −8.8 dBFS (Velvet), so even the fast burst stays well below full scale.

## Not covered

- Release and modifier samples. None exist yet; adding them needs no code change, only new files in a cartridge.
- Listening tests by the owner. Use the audition files or `--play`.
