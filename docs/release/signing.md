# 12.2 Signed builds and the Terminal updater

Issue [#18](https://github.com/arlecchinoOPSource/CW-KBD-01/issues/18).

## Release builds

`.github/workflows/release.yml` follows the release pipeline of [Arlecchino's Terminal Journal](https://github.com/arlecchinoOPSource/Arlecchino-s-Terminal-Journal/blob/main/.github/workflows/release.yml), without its updater steps.

- **Trigger.** Pushing a tag `vX.Y.Z` builds the Windows installer. The tag must match the app version. Include release notes in docs/release/vX.Y.Z.md before tagging.
- **macOS.** The macOS DMG is built only in a manual run with **macos** ticked, because of the AGENTS.md runner rule, or locally.
- **Checksums.** Every build produces `SHA256SUMS-<OS>.txt` next to its installers.
- **Draft release.** On a tag, the files are uploaded to a **draft** release. The owner checks the draft and publishes it by hand.
- **No overwrites.** An asset that already exists is never replaced.

### Local Apple silicon build

From `desktop/` on the release Mac, use a fresh shell and remap the checkout and home directories in Rust diagnostic strings. The unit separator keeps paths with spaces intact.

```bash
set -eu
export CARGO_ENCODED_RUSTFLAGS="--remap-path-prefix=$PWD=/build/desktop"$'\x1f'"--remap-path-prefix=$HOME=/build"
npm run build -- --bundles app -- --locked
app=src-tauri/target/release/bundle/macos/CW-KBD-01.app
codesign --verify --deep --strict "$app"
python3 - "$app" <<'PY'
from pathlib import Path
import sys
for entry in Path(sys.argv[1]).rglob("*"):
    if entry.is_file() and b"/Users/" in entry.read_bytes():
        sys.exit(f"Check embedded user path in {entry.name}")
PY
```

For a DMG, repeat the build with `--bundles dmg` in the same shell. Mount the image and repeat the checks against the enclosed app. Verify notarization separately for Developer ID builds. For an internal ZIP, use `ditto -c -k --keepParent`, extract into an empty directory and verify the extracted signature and resources. Generate checksums from the final archives.

### Signing secrets

The secrets live only in the `release-signing` GitHub environment. They are never stored as repository-wide secrets, so pull requests and ordinary CI cannot read them.

| Secret | Used for |
|---|---|
| `WINDOWS_CERTIFICATE`, `WINDOWS_CERTIFICATE_PASSWORD` | Authenticode for the app and installer: a base64 `.pfx` and its password, timestamped by DigiCert |
| `APPLE_CERTIFICATE`, `APPLE_CERTIFICATE_PASSWORD`, `APPLE_SIGNING_IDENTITY` | Developer ID signing |
| `APPLE_ID`, `APPLE_PASSWORD`, `APPLE_TEAM_ID` | Notarization (an app-specific password) |

- **Without secrets:** Windows builds are unsigned and macOS builds are ad-hoc signed. The workflow prints a notice.
- **With secrets:** the "Verify signatures" step fails the build unless Authenticode reports `Valid`, or unless `spctl` accepts the notarized app.

**Owner setup.** None of this exists yet. The certificates must be bought by the owner (Apple Developer Program; an OV/EV code-signing certificate for Windows).
1. Settings → Environments → New environment `release-signing`.
2. Add yourself as a required reviewer.
3. Limit deployment branches and tags to `main` and `v*`.
4. Add the secrets above.

### Local macOS builds

Until there is a Developer ID, sign local builds by bundle identifier. macOS then keeps the Input Monitoring grant across rebuilds and upgrades:

```sh
codesign -f -s - -r='designated => identifier "com.candidwonder.cwkbd01"' src-tauri/target/release/bundle/macos/CW-KBD-01.app
```

## Test evidence

| Test | Where | Result |
|---|---|---|
| Signed installer verifies | Windows CI | Installer signed with a throwaway self-signed certificate (trusted on that runner only): `Valid` |
| Invalid signature: one byte changed | Windows CI | `HashMismatch`, and the SHA-256 no longer matches |
| Invalid signature: changed resource | macOS, local | `codesign --verify --deep --strict`: "a sealed resource is missing or invalid" |
| Invalid signature: changed executable | macOS, local | "main executable failed strict validation" |
| Checksum mismatch | macOS, local | `shasum -a 256 -c`: "1 computed checksum did NOT match" |
| Upgrade 0.1.0 → 0.1.1 | Windows CI | Preferences unchanged; one uninstall entry, now 0.1.1; app starts |
| Upgrade 0.1.0 → 0.1.1 | macOS, local | App replaced; `prefs.json` identical; Input Monitoring kept (status `Listening`) |
| Recovery: damaged program file | Windows CI | Running the installer again repairs it, and the app starts |
| Recovery: corrupt preferences, no audio device | Windows CI, macOS | See [qualification](qualification.md) |

**Finding.** A tampered copy that was built locally still launched on macOS, because Gatekeeper only checks quarantined downloads. Downloads are protected by notarization (which needs the Developer ID) and by the published checksums. Until notarization exists, the [user guide](../user-guide.md) tells people to check the checksum.

## Terminal updater: evaluation

Terminal ships the Tauri updater. Its packages are signed with minisign (Ed25519) and checked against a public key built into the app, with `requireSignedVersion` turned on. The feed is a `latest.json` on GitHub releases, and the owner holds the key, as described in its [UPDATER_SIGNING.md](https://github.com/arlecchinoOPSource/Arlecchino-s-Terminal-Journal/blob/main/docs/UPDATER_SIGNING.md).

**Recommendation: do not add the in-app updater to 1.0. Reuse Terminal's release pipeline and key-custody process instead.**

- **The updater breaks the privacy promise.** CW-KBD-01 makes no network connections ([privacy audit](privacy.md)), and that matters for an app that reads every key press. An updater has to contact GitHub on a schedule, which needs a CSP and capability change, a disclosure, and probably an opt-in.
- **It needs a key only the owner can create.** Terminal's private key never entered an AI session or the repository, and CW-KBD-01 needs its own key, made by the owner. It also brings a feed, a withdraw workflow and a recovery plan.
- **Manual updates already keep everything.** The upgrade tests above show that a new version installed over the old one keeps preferences and, on macOS, the Input Monitoring grant.

**What is reused now:**
- tag-triggered builds;
- the version check;
- signing that applies only when its secrets exist;
- environment-gated secrets;
- staging on a draft release with no overwrites;
- the rule against starting macOS runners.

**To adopt the updater later:**
1. Copy Terminal's `scripts/minisign.mjs`, `updater-manifest.mjs` and `updater-feed.mjs`, and its `signing.test.mjs` guard.
2. Set `createUpdaterArtifacts` and `plugins.updater` with a CW-only public key.
3. Make update checks opt-in, and update the privacy audit.
