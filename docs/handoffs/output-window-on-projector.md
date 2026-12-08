Project:    glance-core
pass:       output-window-on-projector
STATUS:     COMPLETE
parent:     0eafa2a
result:     this commit, tagged v0.9.10 (its id and push: in the mailbox copy)
written_at: 2026-12-08

# output-window-on-projector: an output opens on its own screen whatever the screens' scales (v0.9.10)

Brief: `~/claude-handoffs/glance-core_2026-12-08_output-window-on-projector_brief.md` (from ControlEhr; its
`docs/READ9.md` section 8 has the cause).

## Why

On 2026-12-07 Amrit set a ControlEhr Slice to On for the PT-RZ570 projector, and a black window opened on the
laptop panel. The projector is 1920 x 1200 at 1x, extended to the right of the built-in panel, which is 2x and main.
- `Output::open` asked winit for the window at `monitor.position()` and `monitor.size()`, both in pixels.
- winit 0.30.13 gives a monitor's position as its CGDisplayBounds origin times THAT monitor's scale (the projector:
  (1728, 0) px).
- But when it creates the window it turns a pixel request into points with the MAIN screen's scale
  (`window_delegate.rs`: `NSScreen::mainScreen ... to_logical`). With a 2x main screen the request became (864, 0)
  and 960 x 600 points, which is on the panel.
- `set_show_window` sets only the level and collection behaviour, so nothing moved the window afterwards.

## What changed (glance-ui)

- `Output::open` now asks for the window in points: the monitor's position and size divided by the monitor's own
  scale (`frame_in_points`). winit passes a request in points through unchanged, so the window gets the monitor's
  bounds. When the scales are the same the result is identical to before. Windows and Linux are unaffected: they use
  borderless full screen on the monitor.
- `examples/output_place.rs`: opens a real output on a named screen through `glance_ui::run`, prints the screens and
  the output's frame size, holds it, then quits.
- `docs/data/output-window-on-projector/measure.swift`: measures from outside where a process's windows and the
  displays are (CGWindowListCopyWindowInfo, CGDisplayBounds, the NSScreen scale).
- Version 0.9.10.

## Proof

- Geometry (`output::tests`). Each test models the monitor's report and winit's main-scale conversion; the window
  must land on the monitor's bounds in points. Arrangements covered:
  - a 1x display right of, left of and above a 2x main screen;
  - a 2x display right of, left of and above a 1x main screen;
  - equal scales.
  A second test pins the old pixel request at (864, 0) 960 x 600 points.
- Live, on the real PT-RZ570 beside the 2x panel (`docs/data/output-window-on-projector/live.txt`, release builds,
  Amrit's go-ahead):
  - Before (v0.9.9 `Output::open`): the output window was at (864, 33) 960 x 600 pt and matched no display.
  - After: the window is at (1728, 0) 1920 x 1200 pt, equal to CGDisplayBounds of the projector. Its frame is
    1920 x 1200 px. The frame is the window's inner_size, which is its points times its scale_factor(), so the
    window's scale is 1, the projector's. The before run's 1920 px over 960 pt gives the panel's 2. This is derived;
    scale_factor() itself was not printed.
- Gates (`docs/data/output-window-on-projector/gates.txt`): fmt, clippy, deny, build and path-guard green. Tests:
  482 passed, 1 failed. The failure is the known `files_swift_parity` (clipS_ProRes 4444.mov is missing from the
  test media folder).

## For the apps

- ControlEhr places output windows on their display itself for now (`controlehr_out::place`,
  `controlehr_native::windows`). With v0.9.10 each window already opens in place, so that code can go when ControlEhr
  bumps. A note with the tag goes to ControlEhr's mailbox once v0.9.10 is tagged.
- GlancEhr and every other app that opens an output on a screen whose scale differs from the main screen's gets the
  fix when it bumps.

## Not changed

- `Screen::position` is still winit's pixels (each monitor's points times its own scale). With mixed scales those
  numbers are not one coordinate space. They are for display only: no window is placed from them.
