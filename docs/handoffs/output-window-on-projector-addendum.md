# output-window-on-projector-addendum: an output window opens exactly on its display, with no opening zoom (v0.9.12)

Brief: `glance-core_2026-12-08_output-window-on-projector-addendum_brief.md` (from ControlEhr). It adds two findings
to v0.9.10's fix:
- AppKit kept a window it created 33 points below the laptop's menu bar.
- The window server's opening zoom overshoots to 100.1 %, one point onto the next display, for about 70 ms.

Built on v0.9.11 (main); v0.9.10 is under it.

## What changed

- **glance-platform `place_show_window(handle, display_id)`.** Call it while the window is hidden. It sets
  `animationBehavior = NSWindowAnimationBehaviorNone`, then calls `setFrame:display:` with the display's
  `CGDisplayBounds`. The bounds are turned into AppKit coordinates with the main display's height (`appkit_frame`).
- **glance-ui `Output::open` on macOS.** It creates the window with `with_visible(false)`, then calls
  `set_show_window` and `place_show_window` (the display id is winit's `native_id`), then `set_visible(true)`. The
  wgpu surface is made after this, at the window's final size. The request is still in points (v0.9.10). Windows and
  Linux are unchanged.
- **Measuring tool:** `docs/data/output-window-on-projector-addendum/snapshots.swift`. Start it before the window
  exists. On a fixed 20 ms schedule it reads `kCGWindowBounds` of the process's layer-1000 window and compares it with
  `CGDisplayBounds`.
- Version 0.9.12.

## Proof

Live runs on the home machine, release builds of `examples/output_place.rs` (the real `Output::open`), each output
held 3 s. Evidence: `docs/data/output-window-on-projector-addendum/live.txt`. Snapshot gap: median 20 ms, max 25 ms.

| run | snapshots on the display's bounds | snapshots covering two displays |
|---|---|---|
| projector (1x, beside the 2x main panel), before (v0.9.11) | 139 / 149 | 4 |
| projector, after, 3 runs | 150 / 150, 150 / 150, 151 / 151 | 0 |
| panel (main, 33 pt menu bar), before | 137 / 149 | 6 |
| panel, after | 149 / 149 | 0 |

- Before, on the projector, the window grows from (1743, 9) 1890 x 1182. It then overshoots to (1727, 0) 1922 x 1200,
  over the panel, at +159 to +222 ms.
- Before, on the panel, the overshoot is (-1, -1) 1730 x 1119, onto the projector.
- After, every snapshot from the first appearance equals the display's bounds.
- The output frame is 1920 x 1200 px on the projector and 3456 x 2234 px on the panel.
- Unit test: `macos::tests::a_displays_bounds_turn_into_appkit_coordinates`.

Not reproduced: the 33 pt push below a menu bar with the point request.
- On this Mac `NSScreen.screensHaveSeparateSpaces` is false, so the projector shows no menu bar.
- The v0.9.11 windows landed at y = 0 once the zoom ended, on the panel too.
- `setFrame:display:` replaces the frame AppKit chose at creation. That is the case ControlEhr measured, 19 / 19.
- It was not measured with separate Spaces on, because turning that on needs a logout.

Gates (`docs/data/output-window-on-projector-addendum/gates.txt`, GLANCE_TESTFILES set, GLANCE_REQUIRE_GPU=1):
- fmt, clippy, deny, build and path-guard are green.
- Tests: 484 passed, 1 failed. The failure is the known `files_swift_parity` (clipS_ProRes 4444.mov is missing).

## For the apps

When ControlEhr bumps to v0.9.12, these can go:
- `controlehr_out::place`;
- the placement in `controlehr_native::windows`;
- its `NSAutomaticWindowAnimationsEnabled = NO` registration.

The note to ControlEhr (r2) replaces v0.9.10's note.
