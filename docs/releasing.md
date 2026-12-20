# Releasing PhotoStore

PhotoStore releases are prepared locally from the workspace and published manually. The current
default release scope is the ARM64 macOS app and CLI. Add Windows artifacts when they are in scope
and have passed the Windows verification steps below. Published assets determine which platforms
and architectures are available for each version.

## Release evidence and screenshots

When the release evidence workflow requires screenshots, capture the real PhotoStore UI with
disposable demo documents; do not open or include private, unsaved, or unrelated artwork. Keep the
compressed source assets in [`docs/screenshots/`](screenshots/) under
`docs/screenshots/<version>/`. PNG is preferred for lossless UI text; readable WebP is also
permitted. Check that each image is legible at the size used in the release notes and README.

For each screenshot, record the feature or fix, disposable demo document, source version or SHA,
what is visibly verified, and any material limit. Use the exact committed image paths in release
Markdown and the README. For a private GitHub repository, use repository-relative links or
tag/commit-pinned raw links that resolve for authorized readers; do not use local file paths or
uncommitted preview URLs. A screenshot can establish the shown UI flow and state only. Menu wiring
or a visible control does not establish full Photoshop parity.

Capture requested or workflow-required screenshots from the final locally built release binary.
They may be committed in a documentation-only follow-up after publication; keep the release tag
immutable and do not rebuild or retag for screenshot documentation. Existing immutable tags remain
unchanged. The current `0.11` release may be supplemented with a screenshot link when its source
version is verified; this procedure does not rewrite older tags retroactively.

## Local release procedure

1. Set the workspace version with `cargo xtask version set <version>` (or the existing
   `target/debug/xtask version set <version>` to reuse the compiled helper) and review the resulting
   `Cargo.toml` and `Cargo.lock` changes. Keep the workspace lockfile consistent.
2. Commit the exact reviewed source as the immutable build reference. Push this source after the
   local build/artifact verification passes and before publishing the release.
3. Build with the shared target directory, low resource settings, one job, and the locked offline
   dependency set when available. For the current macOS scope, package ARM64 with
   [`packaging/macos/package.sh`](../packaging/macos/package.sh).
   Production packaging uses the persistent local signing identity configured at
   `~/Library/Application Support/PhotoStore/signing/release-signing.json` by default. The public
   JSON has `schemaVersion: 1`, `kind: "local"`, `identitySha1`, `certificateSha256`, and
   `keychainPath`. The packager verifies the configured certificate and keychain identity before
   starting Cargo. It never creates or rotates a key. A missing or invalid identity is an error;
   use `MACOS_SIGN_IDENTITY` and optional `MACOS_KEYCHAIN` only to select another valid
   certificate-backed identity. `package-dev.sh` remains the ad-hoc path.
4. Inspect package contents and verify bundle identifier `ai.photostore.app`, version, baked
   source SHA/date, canonical icons, `NOTICE`, `ATTRIBUTION.md`, and license files. Generate
   `SHA256SUMS` and verify the listed artifact bytes and hashes.
5. Verify signatures with strict local checks. The default local certificate uses hardened runtime
   and a stable signing identity, but is not Developer ID and cannot be notarized; describe those
   packages as locally signed and not notarized. A valid Developer ID identity retains Apple's
   secure timestamp and may be notarized when the Apple credentials are configured. Do not
   describe a local-certificate package as notarized or universally trusted.
6. Publish a GitHub release targeting the exact source SHA with `gh`, including the verified
   artifacts for each authorized platform and the checksum file. Publishing creates the version tag
   for that source. Record the tag, commit,
   artifact hashes, and limitations in the goal ledger. The asset-retention workflow keeps assets for
   the three newest published releases and deletes assets from older releases while preserving their
   release records and tags.
7. On macOS, stage and validate the replacement app bundle and preserve unsaved documents. Atomically replace
   the installed app even if PhotoStore is running; do not force-quit it or delete files from a bundle
   its process may still use. Keep the previous bundle as a rollback copy until the process exits and
   the backup identity is verified. The running session may continue using already-loaded code until
   restarted. On Windows, install the verified MSI for the local architecture after the user closes
   any running PhotoStore session. Read back the installed version and source SHA before reporting
   completion.

The current release procedure does not require an external playbook, upstream checkout, Discord
service, or automatic branch-triggered workflow. `.github/workflows/release.yml` and the platform
packaging scripts document optional manual multi-platform recipes; those recipes require their own
credentials, hosts, and evidence before they can be called a release.

## Windows release artifacts

Use a Windows build host with PowerShell 7, .NET SDK, the Rust MSVC toolchain, Microsoft C++ Build
Tools and the Windows SDK. Install the C++ tools and Rust target for the requested architecture.

| Package architecture | Rust target |
| --- | --- |
| `x64` | `x86_64-pc-windows-msvc` |
| `x86` | `i686-pc-windows-msvc` |
| `arm64` | `aarch64-pc-windows-msvc` |

Install WiX 5.0.2 and its matching extensions. For example, to package x64 from the repository root
at the reviewed release commit, run:

```powershell
dotnet tool install --global wix --version 5.0.2
wix extension add -g WixToolset.UI.wixext/5.0.2 WixToolset.Util.wixext/5.0.2
rustup target add x86_64-pc-windows-msvc
$env:CARGO_BUILD_JOBS = '1'
$env:RAYON_NUM_THREADS = '1'
$env:PHOTOSTORE_BUILD_SHA = git rev-parse HEAD
./packaging/windows/package.ps1 -Arch x64
```

The script builds the GUI and CLI with HEIF support and a static C runtime, then writes a
per-machine `photostore-<version>-windows-<arch>.msi` and a
`photostore-<version>-windows-<arch>-portable.zip` to `dist/release` (or `DIST` if set).
Use `-SkipBuild` for a packaging retry only when both target binaries are already verified
as coming from the same release SHA with the same package build settings. A normal local
source install does not establish those properties.

Configure the authorized Authenticode signing method described in
[`packaging/windows/sign.ps1`](../packaging/windows/sign.ps1). The script supports a PFX or
Azure Trusted Signing and emits unsigned artifacts when neither is configured. Keep signing
credentials out of source and logs. Treat unsigned output as local test output unless unsigned
distribution was explicitly authorized and will be identified in the release notes.

Before publishing:

1. Review the packager's PE architecture, GUI/console subsystem, MSI shortcut and CLI version
   checks. If the host could not run the target binary, verify the package on Windows hardware
   for that architecture before claiming it runs there.
2. Check the MSI version, normal install identity, and both packages' binaries, notices and
   licenses. Confirm that the ZIP includes `portable.txt`. Compare the app and CLI version
   output with the recorded build commit. The output abbreviates the SHA, so record the full
   checkout SHA in the release record.
3. For signed packages, verify the MSI and both shipped executables with
   `signtool verify /pa /v <file>`. Confirm the expected signer and timestamp. Hash the final
   MSI and ZIP bytes with `Get-FileHash -Algorithm SHA256`, record the hashes in
   `SHA256SUMS`, and verify the hashes against the files to be uploaded.

For an authorized follow-up adding Windows assets to an existing release, build from the commit
the existing tag resolves to. Keep that tag and the existing binaries intact. Verify the new
files and publish an updated checksum manifest covering the complete asset set. Record the
Windows architectures and signing status in the release notes. Documentation-only changes
can be pushed separately and do not create a version tag or require redeployment.

## Fonts and licenses

Builds made with `CRAFT_FONTS_DIR` may embed the fonts listed in the [craft-fonts attribution
record](https://github.com/storytold/craft-fonts/blob/main/ATTRIBUTION.md). Their SIL Open Font
License texts ship as `OFL-<family>.txt` when those fonts are included. The web build does not
embed them. Preserve `NOTICE`, `ATTRIBUTION.md`, and every bundled asset license in each package.

## Packaging references

- macOS app and DMG: [`packaging/macos/package.sh`](../packaging/macos/package.sh)
- macOS verification: [`packaging/macos/verify.sh`](../packaging/macos/verify.sh)
- Windows MSI and portable ZIP: [`packaging/windows/package.ps1`](../packaging/windows/package.ps1)
- icon regeneration: [`packaging/icons.sh`](../packaging/icons.sh)
- web packaging: [`packaging/web/README.md`](../packaging/web/README.md)
