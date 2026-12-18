# CW-KBD-01 artwork

| Terminal | Mint | Velvet |
| --- | --- | --- |
| ![Terminal](../docs/identity/Terminal.png) | ![Mint](../docs/identity/Mint.png) | ![Velvet](../docs/identity/Velvet.png) |

These 420 × 480 captures show the production web frontend in Chromium. The native bridge supplied simulated state with all three cartridges available and volume at 10/16. No native window chrome or live keyboard input was captured.

| Previous icon | New app icon | 16 px grid enlarged |
| --- | --- | --- |
| ![Before](../docs/identity/before.png) | <img src="../desktop/src-tauri/icons/icon.png" width="128" alt="Device icon"> | ![Small icon](../docs/identity/16px.png) |

The full artwork is in device.svg. Small icons through 32 px use small.svg with fewer details. macOS uses the monochrome tray.svg as a template. Windows uses the color small icon for contrast. Keep the product name CW-KBD-01 and identifier com.candidwonder.cwkbd01.

Run node identity/export.cjs and node identity/banner.cjs from the repository root with Inkscape 1.4.4 and sharp 0.35.4 available. Set INKSCAPE to the executable if it is outside the default location. The banner uses Helvetica Neue and Menlo on macOS. The 1280 × 640 PNG is also suitable for a GitHub social preview. No generator dependencies are bundled with the app.

The Windows workflow compares the executable's product name and individual icon resources with the source ICO. For local macOS checks, build with npm run build -- --bundles app -- --locked from desktop. Inspect Contents/Info.plist, compare Contents/Resources/icon.icns with src-tauri/icons/icon.icns, and verify the app signature with codesign.
