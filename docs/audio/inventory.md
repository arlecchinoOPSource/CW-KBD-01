# Terminal sample inventory

Issue [#5](https://github.com/arlecchinoOPSource/CW-KBD-01/issues/5). Every sound in [Arlecchino's Terminal Journal](https://github.com/arlecchinoOPSource/Arlecchino-s-Terminal-Journal) at commit `acf27db` (December 17, 2026), from `src/assets/sounds/`. Sources, licences and edits come from Terminal's `docs/AUDIO-ASSETS-v2.0.md`. Formats, lengths, peaks, onsets and hashes were measured from the files.

Terminal's record holds the sources and licences for these files; this repository adds what each one means for CW-KBD-01. No sample is copied here yet: banks are prepared in [#8](https://github.com/arlecchinoOPSource/CW-KBD-01/issues/8) in the [cartridge format](cartridge-format.md).

## Summary

| Set | Files | Licence | May CW-KBD-01 redistribute it? | Conditions |
|---|---|---|---|---|
| Thock keys | 11 | CC0 1.0 | Yes | None. Terminal credits the author anyway; do the same. |
| Clicky keys | 8 | CC BY 3.0 | Yes | Show the attribution below in the app, ship the licence text, and say the files were modified. |
| Interface clicks | 3 | CC0 1.0 | Yes | None. Credit Kenney. |
| Arlecchino originals | 3 | Owner's own work | Yes, by the owner | The owner supplied them for Terminal and confirmed on December 17, 2026 that this project uses audio from Terminal. Masters stay with the owner. |

All 25 files are 16-bit PCM WAV at 44.1 kHz. Keys and clicks are mono and peak-normalized; the originals are stereo.

## Thock keys

- **Source:** [Keyboard Soundpack #1 (Typing and Single Keystrokes)](https://opengameart.org/node/122745) by unicaegames, OpenGameArt, file `unicae_games_keyboard_soundpack_1_0.zip`, downloaded November 4, 2026.
- **Licence:** CC0 on the page; the pack readme says "Free to use however you like". Text: Terminal `docs/licenses/unicaegames-keyboard-soundpack-readme.txt`.
- **Recording:** Cherry KC 1000 keyboard, Shure SM7B.
- **Edits in Terminal:** trimmed to the keystroke (≤ 260 ms), 12 ms fade-out, peak −6 dBFS, mono. Clips 008 and 026 (10 kHz noise) and 020 (too quiet) were not used.

| File | From | Length | Peak | Onset | SHA-256 |
|---|---|---|---|---|---|
| `keys/thock/key-01.wav` | keypress-001 | 188 ms | −6.0 dBFS | 1.3 ms | `358f1e0fd4c0ddbc9a5d8d96970b587c847a7550f6c86e2dc16372396789e790` |
| `keys/thock/key-02.wav` | keypress-004 | 172 ms | −6.0 dBFS | 0.9 ms | `3dc02a235063b4707634ec72de1cda844846f5d458feab48a3045a358191e57c` |
| `keys/thock/key-03.wav` | keypress-013 | 159 ms | −6.0 dBFS | 0.5 ms | `12bbf242a420a648e7914ed8f762e3bbbab9e871a0da8cc5e1548761787ed5b9` |
| `keys/thock/key-04.wav` | keypress-017 | 174 ms | −6.0 dBFS | 1.4 ms | `3256bd8b243544b7624dbb08633649b5e89cb74783b4447cb9fdc0e4aebe0608` |
| `keys/thock/key-05.wav` | keypress-019 | 152 ms | −6.0 dBFS | 1.5 ms | `e412ed0e02a94e56b02a3d6a57ef2b8733a18cd7a1e94f53d1fa9d19bbbd00cc` |
| `keys/thock/key-06.wav` | keypress-029 | 163 ms | −6.0 dBFS | 1.1 ms | `3bcc301d9360dae1ccf35b76cb7bd5f84dda4691f7359b625078ffcc2e11e225` |
| `keys/thock/key-07.wav` | keypress-007 | 150 ms | −6.0 dBFS | 1.7 ms | `978e9d2748bc87fd635e0738e09c780fc8fa37549b72df456c537aafd5df74b7` |
| `keys/thock/key-08.wav` | keypress-027 | 194 ms | −6.0 dBFS | 2.0 ms | `a8442117f732de786d6795b9a77bfdd8462bf74086751b6c7fa8dfa1c7c89883` |
| `keys/thock/space.wav` | keypress-012 | 236 ms | −6.0 dBFS | 2.0 ms | `ee464c1cbd770c1961248c6c03831ea65a10cc0fea2ee8e89ce5ba738a3e7385` |
| `keys/thock/enter.wav` | keypress-006 | 176 ms | −6.0 dBFS | 1.8 ms | `e6ee3d68bbc02de78bd333fcb2049c61500ffb5ea4545d0ba147e9f1b7f75a33` |
| `keys/thock/backspace.wav` | keypress-030 | 191 ms | −6.0 dBFS | 1.4 ms | `79323238e7705a3a5ffa9f697339f65abe7ee0d0d8b7ddf4cd8e69a299b4e85b` |

## Clicky keys

- **Source:** [Single Key Press Sounds](https://opengameart.org/content/single-key-press-sounds), OpenGameArt, file `eklee-KeyPresses-cc0-opengameart.zip`, downloaded November 4, 2026. Based on freesound.org sounds [158058](http://freesound.org/people/eklee/sounds/158058/) and [158057](http://freesound.org/people/eklee/sounds/158057/) by eklee.
- **Licence:** [CC BY 3.0](https://creativecommons.org/licenses/by/3.0/). The page says CC BY 3.0 although the file name says "cc0"; follow CC BY 3.0. Text: Terminal `docs/licenses/CC-BY-3.0-eklee-key-presses.txt`.
- **Required attribution:** "Copyright 2012 eklee (freesound.org/people/eklee) · Copyright 2012 qubodup (freesound.org/people/qubodup), extraction of single sounds · CC BY 3.0. Modified: trimmed and levelled."
- **Edits in Terminal:** trimmed to the keystroke (≤ 260 ms, space ≤ 300 ms), 12 ms fade-out, peak −6 dBFS, downmixed to mono.

| File | From | Length | Peak | Onset | SHA-256 |
|---|---|---|---|---|---|
| `keys/clicky/key-01.wav` | eklee-KeyPressMac01 | 245 ms | −6.0 dBFS | 2.0 ms | `9472d39e589f18bea40ae15ba8c43399ad901ef7793b50499cc9ad4e0ff6c776` |
| `keys/clicky/key-02.wav` | eklee-KeyPressMac03 | 203 ms | −6.0 dBFS | 2.0 ms | `e229da152b360013f47d170e1d8efb932144f823efb1f8af2c6b7caf82205971` |
| `keys/clicky/key-03.wav` | eklee-KeyPressMac04 | 225 ms | −6.0 dBFS | 2.0 ms | `8160fc75fe80a47e83b0f593b4c353f56f7ef30c9dbdd0448a3e90c8191383c7` |
| `keys/clicky/key-04.wav` | eklee-KeyPressMac05 | 197 ms | −6.0 dBFS | 2.0 ms | `27d6e30bedb37c038503c6b9f21a05df552cc0c7a2032c08e2043d6a542ab0a0` |
| `keys/clicky/key-05.wav` | eklee-KeyPressMac07 | 221 ms | −6.0 dBFS | 2.0 ms | `413106b91fa07c3ba2cc0068c700e3c6dcfdad706ef296855835aa786ff492d5` |
| `keys/clicky/space.wav` | eklee-KeyPressMac02 | 300 ms | −6.0 dBFS | 1.4 ms | `2246bcea2493a8cfdaec97805a0c231178b44130c5eef436ded3b66d400e283d` |
| `keys/clicky/enter.wav` | eklee-KeyPressOld04 | 204 ms | −6.0 dBFS | 1.6 ms | `17a3f77334c6795e2d062ca283be1e50d3144f0b13bcf40befea8e413983653e` |
| `keys/clicky/backspace.wav` | eklee-KeyPressMac06 | 169 ms | −6.0 dBFS | 2.0 ms | `771dc79ea41fe5e98e9a9cc65680c870ae03d43cc256a7b622e906e3cc55dd8e` |

## Interface clicks

By Kenney ([kenney.nl](https://kenney.nl)), CC0, from the CC0 mirrors [Calinou/kenney-interface-sounds](https://github.com/Calinou/kenney-interface-sounds) and [Calinou/kenney-ui-audio](https://github.com/Calinou/kenney-ui-audio). Licence texts: Terminal `docs/licenses/Kenney-Interface-Sounds-CC0.txt` and `Kenney-UI-Audio-CC0.txt`. Trimmed, faded, peak −8 dBFS, mono.

| File | From | Length | Peak | SHA-256 | Possible use here |
|---|---|---|---|---|---|
| `ui/icon-menu.wav` | Interface Sounds `switch_002` | 148 ms | −8.0 dBFS | `de1daf7dc5c86e7c2e0813c27da262996d4fac535aba730010563c2ee637e4f8` | Device buttons |
| `ui/typesetting.wav` | Interface Sounds `tick_002` | 23 ms | −8.0 dBFS | `809ba680121c569e1b808eaccdbef0cc155ab0e4d00296795c3adbb8d092d8d5` | Volume detents |
| `ui/text-edit.wav` | UI Audio `click1` | 54 ms | −8.0 dBFS | `fa106123e74ac88a95aed37d471e6b4d8528b7dde7fa68e5b2ff9413d9ec33a9` | Cartridge menu |

## Arlecchino originals

Composed in Ableton Live by Arlecchino and supplied on November 4, 2026. Stereo. Not keyboard sounds.

| File | Supplied as | Length | Peak | SHA-256 | Possible use here |
|---|---|---|---|---|---|
| `arlecchino/startup.wav` | `startup - t.wav` | 6.0 s | −5.6 dBFS | `12be25273665b8acfae60ec61101b31d7b0c261136e1addeaad4d0f23193097b` | Power on |
| `arlecchino/close.wav` | `endup - t.wav` | 6.0 s | −6.2 dBFS | `1888b65106658cd489d271250c84ac1603ad9948a8fbd7e0f6eb10be271c23f4` | Power off |
| `arlecchino/error.wav` | `error.wav` | 2.0 s (0.6 s audible) | −5.9 dBFS | `fb25807b67c3f5296a18968b24c25b131022800073b842bb7801487f53f436c1` | Audio device lost |

The "possible use" columns are suggestions for #8; nothing is assigned yet.

## Gaps for #8

- **No release samples.** Terminal sounds on keydown only. The Thock source pack holds typing takes that may contain releases; that needs checking.
- **No modifier samples.** Terminal ignores modifiers.
- **Cartridge assignment is open.** Thock is Terminal's default pack, so it fits the Terminal cartridge. Clicky is brighter and could suit Mint. Nothing in Terminal sounds like a soft "Velvet" board, so Velvet needs a new licensed source or an owner recording.
- **Variant counts are uneven.** Thock has 8 key variants and Clicky has 5. Five is the least that avoids an audible pattern when no variant repeats twice in a row.
