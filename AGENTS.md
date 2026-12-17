# AGENTS.md — CW-KBD-01

CW-KBD-01 is Candid Wonder's offline desktop keyboard sound player for macOS and Windows: swap Terminal, Mint and Velvet cartridges on a pocket-sized 3D device. Read `README.md`, `docs/roadmap.md`, `docs/audit/7.1.md` and the selected issue before work. Work in roadmap order unless the owner says otherwise.

## Local testing and GitHub Actions

- Run the relevant checks and builds locally. Run native macOS builds and tests on a local Mac. Record commands, platform, results and any unverified coverage.
- Skip GitHub-hosted macOS runners. Do not dispatch, retry or trigger them through pushes, pull requests, merges or release jobs without explicit owner approval for that run. `.github/workflows/assets.yml` adds the macOS job only in a manual run with `macos` ticked.
- Check workflow triggers before GitHub writes. If a required check would launch a macOS runner, report the blocker. Never mark skipped checks as passed or bypass branch protection.

## Boundaries

- Stack: Tauri 2 + Rust + TypeScript + Vite + Three.js in `desktop/`, at the versions chosen in `docs/audit/7.1.md`. Explain and document any architecture change before adopting it.
- Bundle ID `com.candidwonder.cwkbd01` and product name `CW-KBD-01` never change.
- Offline: no runtime network requests, downloads or telemetry. Keep the CSP in `desktop/src-tauri/tauri.conf.json` limited to `'self'`.
- Keyboard privacy: reduce key events to a key kind in native code and discard them. Raw keys, text and key history never reach the webview, logs or storage.
- Grant each Tauri capability only when a command needs it.
- `motion/` is the single source for timeline, clip, matrix and LED data; do not copy it into `viewer/` or `desktop/`. Coordinate edits to binary models, use Blender 5.4 or later, and update `models/SHA256SUMS`.
- Sounds: every bundled sample needs a recorded source, licence and edits, its licence text when required, and attribution in the app when required (CC BY 3.0 for the Clicky set).
- Never commit signing keys, credentials, private samples or personal data.

## Pull requests

Branch from `main`, use `.github/pull_request_template.md`, reference the issue and record what was verified and what was not. Include before and after captures for interface or model changes. Never claim Windows or macOS installation, signing, performance or latency results without evidence. Do not merge, publish a release, change repository visibility or close issues without the owner's approval.
