//! Where an output window lands (v0.9.10): `cargo run --release -p glance-ui --example output_place -- <screen name> [seconds]`.
//! Opens the shell, then a (black) output on the first screen whose name contains `<screen name>`, prints the screens
//! and the output's frame size, holds it for `seconds` (default 4) and quits. Measure the window from outside while it
//! is held: `docs/data/output-window-on-projector/measure.swift <pid>` (CGWindowListCopyWindowInfo kCGWindowBounds of
//! the process's windows, CGDisplayBounds and the scale of every display).
//! From its first appearance, every 20 ms (v0.9.12): start `docs/data/output-window-on-projector-addendum/snapshots.swift`
//! (`output_place 7`) first.

use glance_ui::{App, Host, OutputFrame};
use std::time::{Duration, Instant};

struct Probe {
    wanted: String,
    hold: Duration,
    opened: Option<Instant>,
    printed: bool,
    done: bool,
}

impl App for Probe {
    fn frame(&mut self, _ui: &mut egui::Ui, host: &mut Host<'_>) {
        if self.opened.is_none() && !host.screens().is_empty() {
            for s in host.screens() {
                println!("SCREEN {:?} {:?} {}x{} px at ({}, {}) px", s.id, s.name, s.size.0, s.size.1, s.position.0, s.position.1);
            }
            let Some(id) = host.screens().iter().find(|s| s.name.contains(&self.wanted)).map(|s| s.id.clone()) else {
                println!("NO SCREEN named {:?}", self.wanted);
                self.done = true;
                return;
            };
            println!("OPEN {id:?} pid {}", std::process::id());
            host.open_output(&id);
            self.opened = Some(Instant::now());
        }
        if self.opened.is_some_and(|t| t.elapsed() >= self.hold) {
            host.close_output();
            self.done = true;
        }
    }

    fn finished(&self) -> bool {
        self.done
    }

    fn output(&mut self, _gpu: &glance_gpu::Gpu, frame: &OutputFrame) -> Option<wgpu::Texture> {
        if !self.printed {
            println!("OUTPUT {:?} frame {}x{} px", frame.screen, frame.size.0, frame.size.1);
            self.printed = true;
        }
        None
    }
}

fn main() -> Result<(), String> {
    let mut args = std::env::args().skip(1);
    let wanted = args.next().ok_or("usage: output_place <screen name> [seconds]")?;
    let seconds: f64 = args.next().map_or(Ok(4.0), |s| s.parse().map_err(|e| format!("seconds: {e}")))?;
    let hold = Duration::from_secs_f64(seconds);
    glance_ui::run("output_place", (320.0, 200.0), move |_| Ok(Probe { wanted, hold, opened: None, printed: false, done: false }))
}
