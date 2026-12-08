# glance-core CHECKPOINT

Wave: library-container-video (v0.9.13) — CLOSED 2026-12-08. Brief: ~/claude-handoffs/macrate-rs_2026-12-08_length-size-other-containers_brief.md (run from the macrate-rs session). Machine: the home machine. Built on v0.9.12 (cb2ad0c). Previous wave: output-window-on-projector-addendum (v0.9.12, below).

## DONE
- CHANGE: DXVKit Plus v0.17.0 (container_video; DNx and 74 more FourCC names). header::extract_info reads the length, rate and size of MKV / WebM / AVI / MXF headers (VideoCodec::Named) and names AVdn / AVdh by the VC-3 compression ID. schema::CODEC_READER = 2; store::HeaderRead + header_reads_under (replaces codec_clip_ids_under); indexer::backfill_item: a content today's readers read is settled, never read again (no length included); an older row is read once where 0.18.2 adds to it; an unreadable file is not settled. No migration. Version 0.9.13.
- PROOF: tests/container_numbers.rs (5), codec_labels (+5 DNx / CineForm cases), codec_store rewritten; negative controls 2 / 1 / 2 failed. Real muxers: docs/data/library-container-video/real-muxers.txt 46 / 46 agree with ffprobe. GATES: docs/data/library-container-video/gates.txt 6 / 6, tests 490 / 0 (GPU required), 489 / 1 with GLANCE_TESTFILES set (the known files_swift_parity miss). HANDOFF: docs/handoffs/library-container-video.md.
- PUSHED 6c828c9 through tools/push-main.sh; tag v0.9.13 (annotated) on 6c828c9, pushed. MaCrate 0.18.2 pins it (shipped, CrateRelease v0.18.2).
- CI on 6c828c9: lint and macos green, path-guard green; windows FAILED (run 48126615288): `cargo check --all-targets --target x86_64-pc-windows-msvc` could not compile tests/container_numbers.rs (`std::os::unix` file permissions in a_file_that_cannot_be_opened_is_not_settled). Test-only: the library and every consumer build are unaffected; MaCrate 0.18.2 is macOS-only and links no test code. Fixed in 66ca009 (the test is #[cfg(unix)]): CI on main green (lint, macos, windows; run 48134933156), path-guard green; no new tag (the next one carries it).

## NEXT
- Nothing queued for this wave.

---
Wave: output-window-on-projector-addendum (v0.9.12) — CLOSED 2026-12-08. Brief: ~/claude-handoffs/glance-core_2026-12-08_output-window-on-projector-addendum_brief.md (from ControlEhr). Machine: the home machine. Built on v0.9.11 (main; v0.9.10 is under it). Previous wave: library-container-codecs (v0.9.11, below).

## DONE
- CHANGE: glance-platform place_show_window (animationBehavior None; setFrame:display: to CGDisplayBounds in AppKit coordinates, appkit_frame); glance-ui Output::open on macOS creates the window hidden, set_show_window, place_show_window, then shows it. Version 0.9.12.
- PROOF: docs/data/output-window-on-projector-addendum/live.txt (snapshots.swift, fixed 20 ms schedule, gap median 20 ms, max 25). Projector (1x beside the 2x main panel): before (v0.9.11) 139 / 149 snapshots on the bounds, the opening zoom from (1743, 9) 1890 x 1182 and an overshoot to (1727, 0) 1922 x 1200 over the panel for 4 snapshots (~60-80 ms); after 150 / 150, 150 / 150, 151 / 151 from the first appearance. Panel (main, 33 pt menu bar): before 137 / 149 (overshoot (-1, -1) 1730 x 1119 onto the projector for 6 snapshots); after 149 / 149. Unit test: macos::tests::a_displays_bounds_turn_into_appkit_coordinates.
- NOT REPRODUCED: the 33 pt menu-bar push with the v0.9.10 point request (before runs land at y = 0 once the zoom ends); NSScreen.screensHaveSeparateSpaces is false on this Mac, so the projector has no menu bar of its own. setFrame:display: covers that case by construction; not measured with separate Spaces on (it needs a logout).
- SPACES SETTING: NSScreen.screensHaveSeparateSpaces = false read live on the home machine (the projector's visibleFrame equals its frame; the panel's leaves a 33 pt menu bar).
- GATES: docs/data/output-window-on-projector-addendum/gates.txt 5 / 6, tests 484 / 1 (the known files_swift_parity, 182 of 183). HANDOFF: docs/handoffs/output-window-on-projector-addendum.md.
- VERIFIER (cc-kit:verifier, after the push): 21 confirmed, 5 unproven (the full gates, release build of the live runs, Spaces setting, sweep and mailbox result, which it could not re-run or which came after), 3 wrong (the tag and the r2 note were named before they existed; this checkpoint's NEXT was stale): all three done since.
- PUSHED a43f801 through tools/push-main.sh; CI on main green (lint, macos, windows; run 48120963821), path-guard green (runs 48120903770, 48120963897). Tag v0.9.12 (annotated) on a43f801, pushed.
- CONTROLEHR NOTE: ~/claude-handoffs/ControlEhr_2026-12-08_note-from-glance-core_output-window-in-place-r2.md; the v0.9.10 note moved to ~/claude-handoffs/_superseded/.
- SWEPT: freed_mb=3,900.2 trash_mb=0.0 (target/).

## NEXT
- Nothing queued for this wave. ControlEhr drops controlehr_out::place, the placement in controlehr_native::windows and its NSAutomaticWindowAnimationsEnabled registration (and its Syphon flip, v0.9.8) when it bumps from v0.9.5. Open question for Amrit only if wanted: a run with "Displays have separate Spaces" on (needs a logout). Carried over: clipS_ProRes 4444.mov missing from the test media folder (Amrit's call).

---
Wave: library-container-codecs (v0.9.11) — CLOSED 2026-12-08. Brief: ~/claude-handoffs/macrate-rs_2026-12-08_codec-labels-all-formats-and-tidy_brief.md (run from the macrate-rs session). Machine: the home machine. Previous wave: output-window-on-projector (v0.9.10, below).

## DONE
- CHANGE: DXVKit Plus v0.16.0 (container_codec); header::extract_info names MKV / WebM / AVI / MXF codecs (VideoCodec::Container); clip_codec.reader + schema::CODEC_READER = 1 (empty rows from older readers read once more). The source landed inside 0c014cf (v0.9.10, the other session's commit swept it; noted there and here); this commit: tests, version 0.9.11, handoff.
- PROOF: codec_labels (20 container cases), codec_store blank_codecs_from_older_readers_are_read_once_more (negative control fails it). GATES: docs/data/library-container-codecs/gates.txt 6 / 6, tests 484 / 0 (GPU required), and 483 / 1 with GLANCE_TESTFILES set (the known files_swift_parity miss). HANDOFF: docs/handoffs/library-container-codecs.md.
- PUSHED bb411f2 through tools/push-main.sh; CI on main green (lint, macos, windows; run 48005917166). Tag v0.9.11 (annotated) on bb411f2, pushed. MaCrate 0.18.1 pins it.

## NEXT
- Nothing queued for this wave.

---
Wave: output-window-on-projector (v0.9.10) — CLOSED 2026-12-08. Brief: ~/claude-handoffs/glance-core_2026-12-08_output-window-on-projector_brief.md (from ControlEhr). Machine: the home machine. Previous wave: library-codec-writes (v0.9.9, below).

## DONE
- CAUSE confirmed in winit 0.30.13's source: a monitor's position is CGDisplayBounds x its own scale, while a window's pixel request is turned into points with the main screen's scale.
- CHANGE: glance-ui Output::open asks for the monitor's frame in points (frame_in_points); version 0.9.10. Proof tools: crates/glance-ui/examples/output_place.rs, docs/data/output-window-on-projector/measure.swift.
- PROOF: output::tests (a 1x display beside a 2x main and the reverse, right / left / above, equal scales). Live on the PT-RZ570 (1x) beside the 2x main panel, docs/data/output-window-on-projector/live.txt: before (864, 33) 960 x 600 pt; after (1728, 0) 1920 x 1200 pt == CGDisplayBounds, frame 1920 x 1200 px (scale 1).
- GATES: docs/data/output-window-on-projector/gates.txt 5 / 6, tests 482 / 1 (the known files_swift_parity). HANDOFF: docs/handoffs/output-window-on-projector.md.

- VERIFIER (cc-kit:verifier): 14 confirmed, 6 unproven (the live run and full gates, which it was not allowed to re-run; push / tag not done then), 1 wrong (the handoff said the ControlEhr note had gone before it was sent: reworded). The window's scale is derived from frame px / bounds pt (inner_size = points x scale_factor()); scale_factor() itself was not printed.
- PUSHED 0c014cf through tools/push-main.sh; CI on main green (lint, macos, windows; run 48004474873), path-guard green (run 48004474902). Tag v0.9.10 (annotated) on 0c014cf, pushed.
- CONTROLEHR NOTE: ~/claude-handoffs/ControlEhr_2026-12-08_note-from-glance-core_output-window-in-place.md (its controlehr_out::place / controlehr_native::windows placement can go when it bumps).
- SWEPT: freed_mb=4,244.5 trash_mb=0.0 (target/).

## NEXT
- Nothing queued for this wave. ControlEhr drops its own window placement (and its Syphon flip, v0.9.8) when it bumps from v0.9.5. Carried over: clipS_ProRes 4444.mov missing from the test media folder (Amrit's call).

---
Wave: library-codec-writes (v0.9.9) — CLOSED 2026-12-07. Brief: ~/claude-handoffs/macrate-rs_2026-12-07_codec-column-and-rating-keys_brief.md (run from the macrate-rs session). Machine: the home machine. Previous waves: syphon-row-order (v0.9.8, below), library-codec (v0.9.7, git history).

## DONE
- CAUSE: v0.9.7 committed each new row's codec separately (and the backfill once per clip): twice the journal commits per new row (MaCrate's 18,000-clip first index 77.1 s vs 54.7 s on v0.9.6, medians of 3).
- CHANGE: MetadataStore::upsert_with_codec (one transaction with Swift's upsert), set_codecs (the backfill's codecs in one transaction); version 0.9.9.
- GATES: docs/data/library-codec-writes/gates.txt 5 / 6, tests 480 / 1 (the known files_swift_parity). HANDOFF: docs/handoffs/library-codec-writes.md.

- PUSHED a137cda through tools/push-main.sh; CI on main green (lint, macos, windows; run 47935112154), path-guard green (run 47935111998). Tag v0.9.9 (annotated) on a137cda, pushed. MaCrate 0.18.0 pins it.

## NEXT
- Nothing queued for this wave. Carried over: clipS_ProRes 4444.mov missing from the test media folder (Amrit's call).

---
Wave: syphon-row-order (v0.9.8) — CLOSED 2026-12-07. Brief: ~/claude-handoffs/glance-core_2026-12-07_note-from-controlehr_syphon-row-order.md. Machine: the home machine. Previous wave (library-codec / v0.9.7) closed: pushed, CI green, tagged v0.9.7 by the macrate-rs session.

## DONE
- PROOF BEFORE: glance's Syphon server published upside down for GL hosts. Example server crates/glance-platform/examples/syphon_rows.rs + uehr-probe grab --client gl|metal: every grab an exact vertical mirror (0 pixels off mirrored; RGBA and BGRA): docs/data/syphon-row-order/results.txt.
- CHANGE: SyphonServer::publish passes flipped:YES (Syphon's render pass reverses the rows); the texture is expected top-down; version 0.9.8.
- PROOF AFTER: the same 8 grabs upright, 0 pixels off (results.txt).
- USERS: GlancEhr not affected (Amrit does not use Syphon in it; nothing to release). ControlEhr (pin v0.9.5, flips itself) got a note: ~/claude-handoffs/ControlEhr_2026-12-07_note-from-glance-core_syphon-flip-in-publish.md.
- GATES: docs/data/syphon-row-order/gates.txt, 5 / 5 pass, tests 480 / 1 (the known files_swift_parity).
- HANDOFF: docs/handoffs/syphon-row-order.md; mailbox ~/claude-handoffs/glance-core_2026-12-07_syphon-row-order-result.md.
- PUSHED f9b3931 through tools/push-main.sh (from a clean temporary clone: another session's uncommitted glance-library edits are in this tree); CI on main green (lint, macos, windows; run 47931812541), path-guard green (run 47931812578). Tag v0.9.8 (annotated) on f9b3931, pushed.
- SWEPT: freed_mb=5,205.0 trash_mb=0.0 (target/).

## NEXT
- Nothing queued for this wave. ControlEhr drops its own flip when it moves to v0.9.8 (its note). Carried over: clipS_ProRes 4444.mov still missing from the test media folder (Amrit's call). Next core work: the Windows milestone (ROADMAP §7).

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
