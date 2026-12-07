# The packaging kit (macOS)

Project-agnostic scripts that take a Rust app of the Glance family from `cargo build` to a
notarised, stapled DMG with its checksum and exactly one LaunchServices record, the way the Swift
apps' release scripts do it (`glance/scripts/{build,sign,notarize,make-dmg,ls-cleanup,install-from-dmg}.sh`,
read for C3; `docs/handoffs/c3-shell.md` DIAGNOSE 4). Proven on `glance-sample`
(`crates/glance-sample/bundle/app.conf`; results in `docs/06-C3-RESULTS.md` §5).

| Script | Does |
|---|---|
| `bundle.sh <conf>` | `cargo build --release --locked` for `aarch64-apple-darwin` and `x86_64-apple-darwin` at `MIN_MACOS`, `lipo` into one binary, the speed build by default (`lto = "fat"`, `codegen-units = 1`, `opt-level = 3`, through `CARGO_PROFILE_RELEASE_*`; set one in the environment to override), the Intel slice for `x86-64-v3` (every Intel Mac macOS 14 supports has AVX2 / FMA / BMI2), `strip -S` (debug information out, the symbol table kept; refuses if any debug map entry is left), source paths remapped (`--remap-path-prefix` for the cargo home, the repo, the stage's target, the toolchain's rust-src folder when installed; refuses a binary that still holds `$HOME`; the path guard over the finished `.app`), the `.app` assembled in `STAGE_DIR` with `Info.plist` filled from the template; **refuses** when `CFBundleVersion` ≠ `CFBundleShortVersionString` or the bundle id is not the conf's |
| `minos-check.sh <binary \| .app>` | for every slice, every system library and every non-weak symbol the binary imports, checked against Apple's SDK for the slice's own minos (`MacOSX<minos>.sdk`'s `.tbd` stubs) by Apple's linker (`ld -u <symbol>` per library, re-exports followed as dyld does); fails on a symbol or library the minos does not have (MaCrate 0.17.3: `_sqlite3_set_clientdata`, macOS 26+, stopped it at launch on macOS 14 and 15). `bundle.sh` runs it on every build. Only the minos's own SDK is accepted (a newer one passes what the minos lacks): `minos-sdk.sh` puts it in `KIT_SDK_HOME` |
| `minos-sdk.sh [minos]` | fetches `MacOSX<minos>.sdk`'s link stubs (`.tbd` + SDKSettings, no headers, ~150 MB) from Apple's Command Line Tools package as Software Update serves it (no account), pinned by URL and SHA-256, Apple-signed; into `KIT_SDK_HOME` (default `~/Library/Developer/glance-kit/SDKs`), never into a repo. 14.0: CLT 15.0 beta 7 (product 042-32697), the only CLT in Apple's catalog whose macOS 14 SDK is 14.0 |
| `sign.sh <conf> [path]` | Developer ID, hardened runtime, secure timestamp, `entitlements.plist`; strict verify |
| `notarize.sh <conf> [path]` | `notarytool submit --keychain-profile NOTARY_PROFILE --wait`, refuses anything but Accepted (prints the log), `stapler staple` + `validate`, Gatekeeper |
| `dmg.sh <conf>` | UDZO image "`<APP_NAME> <VERSION>`" with the app and an `/Applications` link, file `<APP_NAME>-v<VERSION>.dmg`; the path guard over the image's mounted contents; signed, notarised, stapled; then `<dmg>.sha256`. Leaving (success or failure) it detaches the image, unregisters its staging copy and the mounted one from LaunchServices, then deletes its folder: detaching an image mounted beside the staging copy registers that copy |
| `ls-cleanup.sh <conf>` | targeted `lsregister -u` of the staged copy, of mounted `/Volumes/<APP_NAME>*` copies and of a copy in the kit's temporary folder (`$TMPDIR`, physical path) that is no longer on disk; exit 1 unless the one record left is `INSTALL_DIR/<APP_NAME>.app`; never a database rebuild |
| `install.sh <conf> [dmg]` | mount read-only, Gatekeeper, `ditto` into `INSTALL_DIR`, detach, Gatekeeper + staple check, `ls-cleanup.sh` |
| `release.sh <conf>` | bundle → sign → notarise → DMG → ls-cleanup |

**The rule the kit enforces on what ships.** No build-machine path or account name ever enters a public repo or a released binary: no /Users/<name>, no ~/ expanded, no /private/var/folders, no /Volumes/<private>, no host names, no session URLs. Logs, test output and data files are scrubbed or kept out of git. This is enforced by the pre-push hook, the CI path check and the kit's binary check; none of them may be bypassed, disabled or weakened (no --no-verify, no allow-list for a real path). A hit is fixed at the source, never waved through.

The kit's part: `bundle.sh` refuses a binary that holds `$HOME`, then runs the family's path guard
(`tools/path-guard.sh files`, beside the kit) over the whole `.app`; `dmg.sh` mounts the image it made, read-only, and
runs the same guard over its contents before it is signed. Both stop the release on a hit. The guard also is the repo's
pre-push hook and gate (`tools/path-guard.sh install`, `tools/path-guard.sh check`).

Nothing is staged in or beside the project (`lib.sh` refuses such a `STAGE_DIR`). Identities,
team ids and certificate hashes are masked in everything the kit prints.

## The slots (`app.conf`, sourced by bash)

| Slot | Example (glance-sample) | Note |
|---|---|---|
| `APP_NAME` | `Glance Sample` | the bundle's name, the DMG's volume and file name |
| `BUNDLE_ID` | `com.amritus.glancecore.sample` | at the swap: the Swift twin's id (`com.amritus.glance`) |
| `EXECUTABLE` / `CARGO_PACKAGE` | `glance-sample` | the binary and its package |
| `REPO` | the repo root | |
| `INFO_PLIST` | `Info.plist` | template beside the conf; `@APP_NAME@ @BUNDLE_ID@ @EXECUTABLE@ @VERSION@ @MIN_MACOS@` are filled |
| `VERSION` | the workspace version | both plist version fields get it |
| `MIN_MACOS` | `14.0` | the Swift apps' floor |
| `NOTARY_PROFILE` | `amritus-notary` | a keychain profile its owner stored once (`xcrun notarytool store-credentials <name>`); never a password |
| `SIGN_IDENTITY` | `auto` | `auto` = the first "Developer ID Application" identity in the keychain |
| `INSTALL_DIR` | `/Applications` | the one place the app is registered |
| `STAGE_DIR` | `$TMPDIR/glance-kit/<bundle id>` | outside the project; the kit creates it and uses its physical path (`pwd -P`: `/var/folders/…` becomes `/private/var/folders/…`, the path LaunchServices records), so the conf needs no resolving of its own |
| `DMG_NAME` (optional) | — | the DMG's file name when the releases repo has its own naming (default `<APP_NAME>-v<VERSION>.dmg`) |
| `ICON` (optional) | — | an `.icns` beside the conf, copied to `Contents/Resources/AppIcon.icns` (`CFBundleIconFile` = `AppIcon`) |
| `ENTITLEMENTS` (optional) | the kit's `entitlements.plist` | Swift Glance's two keys: user-selected read-only files, app-scope bookmarks |

The Rust toolchain must have both macOS standard libraries (`KIT_TOOLCHAIN_BIN`; default: the one on
`PATH` when it has both, else rustup's stable). Homebrew's rustc has no x86_64 std.

## Adoption checklist (an app repo taking the kit)

1. Copy `tools/package/` (keep the timestamps: `cp -Rp` / `ditto`) and `.cargo/config.toml`
   (deployment target 14.0). The path guard comes with it: glance-core's `tools/path-guard-setup.sh <app repo>` copies
   `tools/path-guard.sh` and installs the pre-push hook; `tools/path-guard.sh installed` goes into the app's gates. `tools/package/minos-sdk.sh` once per build machine (the
   minos SDK the release gate `minos-check.sh` reads; `bundle.sh` stops without it).
   Set the same speed build in the app's `[profile.release]` (`lto = "fat"`, `codegen-units = 1`,
   `opt-level = 3`) so `cargo build --release` outside the kit builds what ships; keep the app's own `panic` and
   `debug`. Measure before / after (release, several runs, mean and spread) and keep it only when not slower.
2. Write `<crate>/bundle/app.conf` and `Info.plist` from glance-sample's. At the swap the plist
   carries the Swift app's document types and handler ranks exactly (Glance: one `QuickTime Movie`
   type, role Viewer, rank **Default**, `public.movie`, `com.apple.quicktime-movie`,
   `public.mpeg-4`, `public.avi`); a rehearsal or throw-away id uses rank **Alternate** so it never
   becomes the default for anyone's files.
3. The icon: the Swift app's `assets/<App>.icns`, as `ICON`.
4. `release.sh app.conf`, then `install.sh app.conf` on the build machine; the result must end with
   "OK: exactly one record".
5. Publishing (the app's releases repo, tag `v<version>`, the DMG and its `.sha256`, notes) is the
   app's own release step, not the kit's.
6. Windows: not in this kit (MSIX / installer and Artifact Signing come with the Windows milestone,
   C4).
