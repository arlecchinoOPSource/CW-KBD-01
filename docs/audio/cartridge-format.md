# Cartridge format

Issue [#5](https://github.com/arlecchinoOPSource/CW-KBD-01/issues/5). A cartridge is one sound bank: a folder of WAV files and a `cartridge.json` manifest. The app ships three, one per slot: Terminal, Mint and Velvet. Playback is [#6](https://github.com/arlecchinoOPSource/CW-KBD-01/issues/6), keyboard input is [#7](https://github.com/arlecchinoOPSource/CW-KBD-01/issues/7), and the banks themselves are [#8](https://github.com/arlecchinoOPSource/CW-KBD-01/issues/8).

## Layout

```
sounds/
  terminal/
    cartridge.json
    key-01.wav … key-08.wav
    space.wav  enter.wav  backspace.wav
    LICENSES/            licence texts the samples require
  mint/
  velvet/
```

Cartridges are bundled with the app and read only from there. Nothing is downloaded, and there is no user import.

## Key groups

Native input (#7) reduces every key event to one group and an edge (press or release), then drops it. The character, key code and timing are never stored, logged or sent to the webview. The groups are the only keyboard detail a cartridge ever sees.

| Group | Keys |
|---|---|
| `key` | Keys that type a character: letters, digits, punctuation, symbols, numpad digits and operators |
| `space` | Space |
| `enter` | Return, Enter, numpad Enter |
| `backspace` | Backspace, Delete (forward delete) |
| `modifier` | Shift, Control, Option/Alt, Command/Windows, Caps Lock, Fn |
| `other` | Tab, Escape, arrows, Home, End, Page Up/Down, Insert, function keys, media keys |

Auto-repeat of a held key produces no further presses. Keys used while the user composes text in an input method (IME) count like any other key; the character is still never seen.

## Fallback rules

A cartridge must define `key.press`. Everything else is optional and falls back as follows:

| Missing | Plays |
|---|---|
| `space`, `enter`, `backspace` or `other` press | `key` press |
| `modifier` press | Nothing. Modifiers mostly start shortcuts, so a fallback click would double the sound of every shortcut. |
| A group's `release` | That group's fallback `release` (`key` for most groups, nothing for `modifier`), then nothing |

So a minimal cartridge is a list of `key` presses. Terminal's packs map directly: `key`, `space`, `enter` and `backspace` presses, with no releases or modifiers.

## Variants

- A group's `press` (and `release`) is a list of one or more files.
- Each event picks a random variant other than the one that group played last, so fast typing does not machine-gun. Groups track their last variant separately.
- Each voice then gets a small jitter: playback rate × 0.97–1.03 and gain 0.85–1.0, the same values Terminal uses. A cartridge may narrow or turn off the jitter (`jitter`).
- Aim for at least five `key` press variants. One variant is allowed for the other groups.

## Sample requirements

| | Press | Release |
|---|---|---|
| Format | WAV, 16-bit PCM, mono | same |
| Sample rate | 44.1 or 48 kHz (resampled to the device rate at load) | same |
| Length | ≤ 300 ms | ≤ 200 ms |
| Onset | Sound starts within 2 ms of the file start | same |
| Peak | −6 dBFS or lower, no clipped samples | −9 dBFS or lower |
| Tail | Fades to silence (12 ms fade-out), no DC offset | same |

Compressed formats are excluded, because encoder delay adds latency. All Terminal key samples already meet these limits (see the [inventory](inventory.md)).

## Manifest

```json
{
  "format": 1,
  "id": "terminal",
  "name": "Terminal",
  "slot": 1,
  "gain_db": 0,
  "jitter": { "rate": 0.03, "gain": 0.15 },
  "groups": {
    "key":       { "press": ["key-01.wav", "key-02.wav", "key-03.wav", "key-04.wav", "key-05.wav", "key-06.wav", "key-07.wav", "key-08.wav"] },
    "space":     { "press": ["space.wav"] },
    "enter":     { "press": ["enter.wav"] },
    "backspace": { "press": ["backspace.wav"] }
  },
  "samples": {
    "key-01.wav": {
      "sha256": "358f1e0fd4c0ddbc9a5d8d96970b587c847a7550f6c86e2dc16372396789e790",
      "source": "https://opengameart.org/node/122745 (unicaegames, keypress-001)",
      "license": "CC0-1.0",
      "attribution": null,
      "changes": "Trimmed to 188 ms, 12 ms fade-out, peak -6 dBFS, mono"
    }
  },
  "notices": []
}
```

| Field | Rule |
|---|---|
| `format` | Integer, `1`. The app refuses a cartridge with a format it does not know. |
| `id` | Lowercase letters, matches the folder name. |
| `name` | Shown on the display and in the cartridge menu. |
| `slot` | 1, 2 or 3: Terminal, Mint, Velvet. Unique. |
| `gain_db` | Level trim for the whole cartridge, −12 to 0. Default 0. |
| `jitter` | Optional. `rate` 0–0.05 (± fraction) and `gain` 0–0.3 (largest cut). Default `{ "rate": 0.03, "gain": 0.15 }`. |
| `groups` | Object keyed by group name. Each group has `press` and optionally `release`, each a non-empty list of file names. Unknown group names are refused. |
| `samples` | Exactly one entry per file used in `groups`. `sha256` of the file, `source` (URL or "owner recording" plus the original clip), SPDX `license` (or `LicenseRef-Owner` for the owner's work), `attribution` (exact text when required, otherwise `null`), `changes` (edits made, or `null`). |
| `notices` | Licence files under `LICENSES/` that must ship with the cartridge. Required whenever a sample's licence requires its text. |

The app checks each cartridge when it loads it: format, groups, file presence, hashes and audio format. If any check fails, that cartridge's slot shows as empty, the other cartridges still load, and nothing about the failure is logged beyond the cartridge id and the rule that failed.

## Attribution

Every `attribution` that is not `null` appears in the app's About view, grouped by cartridge, with its licence name and a link. The CC BY 3.0 Clicky samples are the first that need it.

## Out of scope

- Per-key samples (a different sound for each letter): groups keep the input record to six kinds.
- User cartridges or downloads.
- Stereo panning by key position: that would need key position, which input does not keep.
