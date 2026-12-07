# v0.9.8: the Syphon server publishes upright

Brief: ControlEhr's note `~/claude-handoffs/glance-core_2026-12-07_note-from-controlehr_syphon-row-order.md`.

## Finding
`SyphonServer::publish` (v0.9.0 to v0.9.7) passed `flipped:NO`, so Syphon copied wgpu's top-down rows as they are into
an IOSurface that GL hosts read bottom-up. Syphon-Framework f476167 blits a BGRA texture and draws an RGBA one through
its render pass, unflipped. uehr-probe's GL client, which shows the frame the way a GL host such as Arena does, sees the
picture upside down. Arena itself was not tried with glance's server. UE:hr's Metal server, which also published
top-down with `flipped:NO`, did show upside down in Arena (UE:hr `docs/DIAGNOSE-w1d.md`, confirmed by eye).

## Change (glance-platform)
- `publish` passes `flipped:YES`: Syphon's render pass reverses the rows on the GPU. `publish` now expects the texture
  top-down (row 0 on top), as wgpu draws it. The doc comment says so.
- `examples/syphon_rows.rs`: a Syphon server with no window that shows a 1920x1080 picture (red rows 0..32 on top,
  green at the bottom, and between them red = x mod 256, green = y mod 256), RGBA or BGRA. It runs the run loop so
  Syphon's directory sees it. pollster is a macOS dev-dependency.
- Version 0.9.8.

## Proof (`docs/data/syphon-row-order/`: results.txt, exact.py)
`uehr-probe grab --client gl|metal --check none`, 30 frames, first and last PNG checked pixel by pixel:
- before (`flipped:NO`): every grab is an exact vertical mirror, 0 pixels off mirrored (GL and Metal, RGBA and BGRA).
- after (`flipped:YES`): every grab is upright, 0 pixels off (the same 8 grabs). The probe received 50-56 fps both
  ways; the example's ~16 ms loop sets that pace, so it does not measure the cost of the flip.

## Who uses it
- GlancEhr pins v0.9.2 and has a Syphon feed in code, but Amrit does not use Syphon in GlancEhr: nothing to release.
- ControlEhr (pin v0.9.5) flips rows itself before `publish`. When it moves to v0.9.8 it has to drop that flip.
  Note: `~/claude-handoffs/ControlEhr_2026-12-07_note-from-glance-core_syphon-flip-in-publish.md`.
- No other repo on the home machine calls `SyphonServer`.

## Not in this commit
- Another session (macrate-rs, "MaCrate 0.18") left uncommitted glance-library edits (indexer.rs and store.rs:
  `upsert_with_codec`, `set_codecs`) in this clone during the wave. They are not part of v0.9.8, and the gates ran
  (finished 22:47) before those edits (23:03). That session's checkpoint commit 02ff984 (CHECKPOINT.md only) was local
  and goes out with this push. Sweep removed `target/` at 23:07, while nothing was building.
- The before grabs were made from a build with the flag set back to `NO` for one run. File times: after grabs
  22:43, before grabs 22:44, flag restored 22:44.

## Gates (`docs/data/syphon-row-order/gates.txt`)
5 of 5 pass (fmt, clippy, deny, build, path guard). Tests: 480 passed, 1 failed, the known `files_swift_parity`
(182 != 183, the missing ProRes 4444 clip, as in v0.9.3-v0.9.7). After the gate run only the doc comment of `publish`
changed (the wording above). `cargo fmt --check` and the path guard were run again on it.
