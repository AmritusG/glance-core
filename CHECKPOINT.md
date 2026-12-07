# glance-core CHECKPOINT

Wave: library-codec (v0.9.7) — CLOSED 2026-12-07. Brief: ~/claude-handoffs/macrate-rs_2026-12-07_codec-column-and-rating-keys_brief.md (run from the macrate-rs session). Machine: the home machine. Previous wave (kit-minos-check / v0.9.6) closed; its checkpoint is in git history.

## DONE
- CHANGE (glance-library only): each clip's codec label, read at index time from the header read the indexer already makes (`HeaderInfo.codec`, `VideoCodec::label`, `dxv_label` moved from MaCrate); `clip_codec` table created on first use (not a migration: grdb_migrations stays at Swift's 12); store set_codec / codec_clip_ids_under / codecs_by_clip_id, cell codec; the indexer backfills a missing codec once (diag `codec backfill under …`); `ClipSort::CodecAZ` ("codecAZ", "Codec (A → Z)") in SQL and the folder sort; version 0.9.7.
- PROOF: tests/codec_labels.rs, tests/codec_store.rs (synthetic fixtures); gates (docs/data/library-codec/gates.txt) 5 / 6, tests 480 / 1 (the known files_swift_parity, clipS_ProRes 4444.mov missing).
- HANDOFF: docs/handoffs/library-codec.md.
- PUSHED 4933254 through tools/push-main.sh; CI on main green (lint, macos, windows; run 47924254365), path-guard green (run 47924254351). Tag v0.9.7 (annotated) on 4933254, pushed. MaCrate 0.18.0 pins it (macrate-rs).

## NEXT
- Nothing queued for this wave. Carried over: clipS_ProRes 4444.mov still missing from the test media folder (Amrit's call). Next core work: the Windows milestone (ROADMAP §7).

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
