# glance-core CHECKPOINT

Wave: kit-minos-check (v0.9.6) — CLOSED 2026-12-07. Brief: ~/claude-handoffs/macrate-rs_2026-12-07_launch-crash-macos15_brief.md (run from the macrate-rs session). Machine: the home machine. Previous wave (kit-rust-src-remap / v0.9.5) closed; its checkpoint is in git history.

## DONE
- CAUSE: glance-library linked the system SQLite on macOS; rusqlite 0.41 binds sqlite3_set_clientdata (macOS 26+ in /usr/lib/libsqlite3), so MaCrate 0.17.3 (minos 14.0) stops at launch on macOS 14 / 15.
- CHANGE: glance-library rusqlite "bundled" on every target; tools/package/minos-check.sh (ld -u per library against MacOSX<minos>.sdk's .tbd) run by bundle.sh; tools/package/minos-sdk.sh (Apple's CLT 15.0 beta 7 SDK package, pinned, Apple-signed, into ~/Library/Developer/glance-kit/SDKs); README; serde_json 1.0.157 (RUSTSEC-2026-0649 / -0650); version 0.9.6.
- PROOF (docs/data/kit-minos-check/): shipped MaCrate 0.17.3 FAILS (set_clientdata only), Glance 0.19.3 / CueGlance 1.5.3 / GlEnc 1.8.3 PASS; controls strong FAIL / weak PASS / new framework FAIL / weak framework PASS; 0.17.3's source rebuilt by the kit stops at the gate.
- GATES (gates.txt): 5 / 6 green; tests 473 / 1 (the known files_swift_parity, clipS_ProRes 4444.mov missing).
- HANDOFF: docs/handoffs/kit-minos-check.md.

- PUSHED 89cb524 through tools/push-main.sh; CI on main green (lint, macos, windows; run 47870446467), path-guard green. Tag v0.9.6 (annotated) on 89cb524, pushed.
- MaCrate 0.17.4 on v0.9.6 passes the gate (macrate-rs 2dcbdfa, docs/data/p5/gate-0.17.4.txt), released. Notes in the mailbox for glance-rs, cueglance-rs, glenc-rs (`<app>_2026-12-07_note-from-macrate-rs-kit-minos-check.md`: take tools/package/ at the next release; no release needed, their shipped binaries pass).

## NEXT
- Nothing queued for this wave. Carried over: clipS_ProRes 4444.mov still missing from the test media folder (files_swift_parity; Amrit's call). Next core work: the Windows milestone (ROADMAP §7).

## STATE
- Other sessions push to glance-core main from their own clones (GlancEhr's did, v0.9.0): `git fetch` and compare with origin/main before committing a version or tagging.
- glance-core, DXVKit-Plus and glenc-public are PUBLIC; the old history is only in the private bundles (~/claude-handoffs/backups/<repo>/<repo>_pre-scrub_2026-11-21.bundle). Never push a bundle.
- Gates on the home machine: set GLANCE_TESTFILES to the test media folder, GLANCE_REQUIRE_GPU=1; `tools/path-guard.sh check` is a gate.
- main is protected: push with tools/push-main.sh (rule 11, CLAUDE.md "Pushing"). Tags: git push origin <tag>.
- A changed tools/path-guard.sh or .gitleaks.toml goes to glance-core main first, then tools/path-guard-setup.sh and a commit in every other repo (DXVKit-Plus's and glenc-public's CI compare their copy with glance-core's).
- The kit's temporary folder is KIT_TMP (lib.sh): physical ${TMPDIR:-/tmp}. A record of the app's id under it whose path is gone is the kit's own (ls-cleanup.sh).

## OPEN

## IDEAS
- Windows: Media Foundation reader / writer behind glance-encode's platform module (with DXVKit Plus's Windows backend).
- Kit: dmg.sh's mount point in its own folder, away from the staging copy (runs E and I of kit-dmg-record-fix register nothing): removes the cause; the trap's unregister then has nothing to do. Or an unregister straight after the guard's detach, so the record does not live through the notarise wait.
- Kit: macOS 27 prints a deprecation warning for `hdiutil create / attach / detach` ("use diskutil image ..."); move when it stops working or earlier.
