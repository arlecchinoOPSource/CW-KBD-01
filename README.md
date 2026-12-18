# CW-KBD-01

Candid Wonder’s compact desktop keyboard sound player. Swap Terminal, Mint and Velvet cartridges on a pocket-sized 3D device.

![Candid Wonder CW-KBD-01](docs/identity/banner.png)

**Status** • [Version 1.0.0 release candidate](docs/release/v1.0.0.md) with three sound cartridges. [View the player](identity/README.md). See the [implementation order](docs/roadmap.md), [milestones](../../milestones) and [open work](../../issues).

## Run the silent prototype

Use Node.js 24, npm and Python 3. From the repository root run

```sh
cd viewer
npm ci
npm run build
python3 validate.py
```

Open the generated CW-01-Oak.html in a WebGL 2 browser. After building, it runs offline. Select a cartridge, drag the dial or play the demo. The desktop design will keep only the rainbow header, straight-on player on oak and cartridge menu. The demo toolbar belongs to this prototype.

## Run the desktop app

The Tauri 2 app lives in desktop/. It needs Node.js 24, Rust 1.90 or later and, on Windows, the Microsoft C++ build tools.

```sh
cd desktop
npm ci
npm run dev      # development window with reload
npm run build    # CW-KBD-01.app and .dmg on macOS, NSIS installer on Windows
```

Bundle ID `com.candidwonder.cwkbd01`. It must never change after release: it names the preferences folder and ties signing and updates together. The app loads CW-01.glb and the display atlas from its own bundle and makes no network requests. [Icon sources and screenshots](identity/README.md).

## Asset map

- **models/CW-01-Phase-5.blend** is the animated master. Jump to frame 1 for the 15-second loop. Use the clean version for static edits. Earlier checkpoints and cartridge masters live in models/archive.
- **motion/** contains the Blender animation scripts, LED artwork generator and clearance reports. It is the single source for timeline.json, clip_samples.json and matrix.json, which the viewer reads from there. Run motion.py with the clean blend open from that directory in a scratch copy.
- **viewer/CW-01.glb** is the runtime model. Its 13 nodes and 11 clips use meters and Y up. Display and Indicator are driven by viewer.js. The tabletop is generated separately by oak.js.
- **viewer/build.py** regenerates the GLB from the Phase 5 master in Blender. Run it from viewer after regenerating the display atlas:

  ```sh
  cd viewer
  python3 ../motion/matrix.py viewer   # desktop LED labels → CW-01-LED.png
  python3 atlas.py                     # needs Pillow → atlas.png, ready.png
  ```

  Without `viewer`, matrix.py writes the Blender master labels into motion/. CI checks that the committed motion atlas matches matrix.py.
- **Blender version.** The masters are Blender 5.4 files, saved with 5.4.0 Alpha (build 8306860f963f, 2026-11-04). Use Blender 5.4 or later. Older versions drop data from these files, so build.py and motion.py refuse to run on them. Re-save the masters once 5.4 stable is out, then update models/SHA256SUMS.
- [Motion and control close-ups](docs/CW-01-Motion-Study.jpg)

## Contributing

Branch from main, reference an issue in the pull request and record test results. Keep device changes reviewable with before and after captures. Coordinate edits to binary models. Keep raw keyboard events out of logs and never commit signing credentials, private samples or personal data.

## License

Code, models and artwork are released under the [MIT License](LICENSE). Three.js is MIT licensed too; see viewer/THREE-LICENSE.txt.

The cartridge sounds come from [Arlecchino's Terminal Journal](https://github.com/arlecchinoOPSource/Arlecchino-s-Terminal-Journal) and keep their own licenses:
- **Mint:** Clicky by eklee and qubodup, CC BY 3.0, trimmed and levelled.
- **Terminal and Velvet:** Thock by unicaegames, CC0 1.0.

Each cartridge ships its license file, and the app's About panel shows the credits. desktop/src-tauri/THIRD-PARTY-NOTICES.txt holds the license of every library in the app. Regenerate it with `python3 src-tauri/notices.py` from desktop/ after changing dependencies; CI fails if it is stale.

## Using the app and reporting problems

- [User guide](docs/user-guide.md): install, the macOS permission, privacy, troubleshooting and uninstall.
- [Security policy](SECURITY.md): report vulnerabilities privately.
