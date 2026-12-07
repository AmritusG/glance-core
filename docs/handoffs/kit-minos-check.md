Project:    glance-core
pass:       kit-minos-check
STATUS:     COMPLETE
parent:     dec1cd1
result:     this commit, tagged v0.9.6 (its id and push: in the mailbox copy)
written_at: 2026-12-07

# kit-minos-check: bundled SQLite in glance-library, and a release gate for symbols newer than the minos (v0.9.6)

Brief: `~/claude-handoffs/macrate-rs_2026-12-07_launch-crash-macos15_brief.md` (run from the macrate-rs session). A
user's crash report: MaCrate 0.17.3 (minos 14.0) stops at launch on macOS 15.8.3, `Symbol not found:
_sqlite3_set_clientdata`, expected in `/usr/lib/libsqlite3.dylib`. The full result (MaCrate 0.17.4, the other apps)
is macrate-rs's handoff `docs/handoffs/p5-launch-crash-macos15.md`.

## Cause

- `glance-library` took rusqlite **without** "bundled" on macOS, so it linked the system SQLite. rusqlite 0.41 calls
  `sqlite3_set_clientdata` (SQLite 3.44) in its busy handler, trace and preupdate hooks (`inner_connection.rs:360`).
- The build SDK's `libsqlite3.tbd` lists it from macOS 26 (SDK 26.5: current-version 382; 27.0: 406; 27.2: 408); the
  14.0 SDK (349.1) and 15.4 SDK (360.1) do not (`docs/data/kit-minos-check/sdk.txt`). A C function of libsqlite3
  carries no availability attribute, and ld only knows what the build SDK's `.tbd` exports, so the link at minos 14.0
  succeeded and nothing warned.

## What changed

1. `crates/glance-library/Cargo.toml`: rusqlite with "bundled" on every target (it was the system SQLite on macOS,
   bundled elsewhere). libsqlite3-sys 0.39.1 compiles SQLite 3.54.1's amalgamation in (system SQLite on macOS 27:
   3.54.0). Only MaCrate depends on glance-library.
   Differences between the bundled build and Apple's that were checked against glance-library's SQL:
   - `SQLITE_DEFAULT_FOREIGN_KEYS=1` in the bundled build: every connection that writes already sets
     `PRAGMA foreign_keys` itself (store.rs 284 / 288, measurements.rs 91; migrations toggle it as GRDB does).
   - `SQLITE_MAX_VARIABLE_NUMBER` 32,766 (Apple: 500,000): the long `IN (…)` lists (`cell_metadata_by_path`,
     `tags_by_path`, `tags_by_clip_id`) get at most 500 values from every MaCrate caller (Swift's chunking).
   - No triggers in the schema (so `recursive_triggers` and REPLACE-delete triggers do not apply); FTS5 is in both; no
     math functions, `DELETE … LIMIT` or FTS4 in the SQL.
   - Apple's build defaults `journal_size_limit` 32768, `checkpoint_fullfsync` 1, `secure_delete` FAST; the bundled
     one -1, 0, 0. None changes the file format; the library is in `journal_mode` DELETE.
2. `tools/package/minos-check.sh` (new): for each slice, every system library the binary loads and every non-weak
   symbol it binds is checked by Apple's linker against Apple's SDK **for that slice's minos**:
   `ld -platform_version macos <minos> <sdk> -syslibroot MacOSX<minos>.sdk <library>.tbd -u <symbol>…`, one library
   at a time (two-level namespace; ld follows the `.tbd`'s re-exports as dyld does). A library missing from the minos
   SDK fails unless loaded weakly; weak symbols pass; a non-system library fails. Only `MacOSX<minos>.sdk` itself is
   accepted.
3. `tools/package/minos-sdk.sh` (new): fetches the minos SDK's link stubs (`.tbd` + SDKSettings, 4,600 files,
   148 MB, no headers) into `KIT_SDK_HOME` (default `~/Library/Developer/glance-kit/SDKs`), never into a repo.
   Source: Apple's own Command Line Tools package as Software Update serves it, no account: product 042-32697 of the
   macOS 14 catalog, "Command Line Tools beta 7 for Xcode" 15.0, `CLTools_macOSNMOS_SDK.pkg`, sha256 `fa3eb19e…`,
   pkgutil "signed Apple Software"; its SDK is `MacOSX14.0.sdk` (Version 14.0, 23A5326c). It is the only CLT package
   left in Apple's catalog whose macOS 14 SDK is 14.0 (the next, 15.3 / 052-59890, carries 14.4).
4. `tools/package/bundle.sh` runs `minos-check.sh` on the assembled app after the path guard: a release stops there.
   README: both scripts, and `minos-sdk.sh` once per build machine in the adoption checklist.
5. serde_json 1.0.154 → 1.0.157 in the lock (RUSTSEC-2026-0649 and -0650 were published since v0.9.5 and failed
   `cargo deny`). Workspace version 0.9.6.

## Which source of truth, and why

- **The linker's own availability checks do not catch it**: MaCrate 0.17.3 linked at minos 14.0 against the 27.2 SDK
  without a warning (ld has no per-symbol introduction data for a plain C export; `$ld$hide$os…` entries exist only
  where Apple wrote them, and libsqlite3.tbd has none). The rebuilt 0.17.3 below shows the same.
- **The minos SDK's `.tbd` files, read by ld, do**: `-u _sqlite3_set_clientdata` against `libsqlite3.tbd` exits 1 with
  the 14.0 and 15.4 SDKs and 0 with 26.5, 27.0 and 27.2 (`sdk.txt`). They are Apple's own record of what that macOS
  release exports, and ld resolves them exactly as dyld will. A newer SDK (the 15.4 one on this machine) would pass a
  symbol added in 14.1–15.4, so only the minos's own SDK is accepted.
- Caveat: the 14.0 SDK is CLT 15.0 beta 7's (build 23A5326c); the final 14.0 SDK (Xcode 15.0) needs an Apple ID
  download. A symbol removed between beta 7 and 14.0 final would pass here; none is expected in what the family uses.

## Proof (`docs/data/kit-minos-check/`)

- `installed-apps.txt`: the shipped binaries. MaCrate 0.17.3 (sha256 1eac17c1…, the release's) **FAILS** on
  `_sqlite3_set_clientdata` in both slices and on nothing else (548 / 547 symbols, 31 libraries). Glance 0.19.3,
  CueGlance 1.5.3 and GlEnc 1.8.3 **PASS** (30 libraries, 375–421 symbols each; none links libsqlite3).
- `controls.txt`: a C program calling `CFAllocatorAllocateTyped` (CoreFoundation, macOS 15) strongly FAILS, weakly
  PASSES; one linking `AccessoryAccess.framework` (not in macOS 14) FAILS, weakly linked PASSES.
- MaCrate's 0.17.3 source (a6d7c70) rebuilt by this kit: `bundle.sh` stops at the gate (`rebuild-0.17.3.txt`).
  0.17.4 on this tag must pass it: that run is macrate-rs's (`docs/data/p5/`), after the tag.
- `gates.txt`: fmt, clippy, deny, build, path-guard green; tests 473 passed / 1 failed, the known
  `files_swift_parity` (clipS_ProRes 4444.mov missing from the test media folder, as v0.9.3–v0.9.5).

## For the apps

- MaCrate: pin v0.9.6 and the kit's copy in 0.17.4 (this pass).
- Glance, CueGlance, GlEnc: their shipped binaries pass the gate; no release needed. Take `tools/package/` (cp -Rp) at
  the next release and run `tools/package/minos-sdk.sh` once on the build machine (notes in the mailbox).
