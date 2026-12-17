# CW-KBD-01

Candid Wonder’s compact desktop keyboard sound player. Swap Terminal, Mint and Velvet cartridges on a pocket-sized 3D device.

![CW-01 on the approved oak tabletop](docs/CW-01-Oak.jpg)

**Status** • Interactive model complete. Desktop and audio development begins with [Phase 7](../../issues/1). See the [implementation order](docs/roadmap.md), [milestones](../../milestones) and [open work](../../issues).

## Run the silent prototype

Use Node.js 24, npm and Python 3. From the repository root run

```sh
cd viewer
npm install
npm run build
python3 validate.py
```

Open the generated CW-01-Oak.html in a WebGL 2 browser. After building, it runs offline. Select a cartridge, drag the dial or play the demo. The desktop design will keep only the rainbow header, straight-on player on oak and cartridge menu. The demo toolbar belongs to this prototype.

## Asset map

- **models/CW-01-Phase-5.blend** is the animated master. Jump to frame 1 for the 15-second loop. Use the clean version for static edits. Earlier checkpoints and cartridge masters live in models/archive.
- **motion/** contains the Blender animation scripts, LED artwork generator and clearance reports. Run motion.py with the clean blend open from that directory in a scratch copy.
- **viewer/CW-01.glb** is the runtime model. Its 13 nodes and 11 clips use meters and Y up. Display and Indicator are driven by viewer.js. The tabletop is generated separately by oak.js.
- **viewer/build.py** regenerates the GLB from the Phase 5 master in Blender. Run from viewer after generating ready.png with atlas.py using Pillow. The source master was saved with Blender 5.4 Alpha.
- [Motion and control close-ups](docs/CW-01-Motion-Study.jpg)

## Contributing

Branch from main, reference an issue in the pull request and record test results. Keep device changes reviewable with before and after captures. Coordinate edits to binary models. Keep raw keyboard events out of logs and never commit signing credentials, private samples or personal data.

Private development project. License selection and audio redistribution review are pending. See viewer/THREE-LICENSE.txt for Three.js attribution.
