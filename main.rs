mod theme;
mod logos;
mod sys_info;
mod ui;
mod vendor_logos;

use crossterm::event::{self, Event, KeyCode};
use logos::resolve_logo;
use std::io;
use std::time::{Duration, Instant};
use sys_info::Telemetry;

fn main() -> io::Result<()> {
    let logo_override = std::env::args().skip_while(|a| a != "--logo").nth(1);

    let mut telemetry = Telemetry::new();
    let logo = resolve_logo(logo_override.as_deref(), &telemetry.fastfetch.distro_id);

    let mut terminal = ratatui::init();
    let tick_rate = Duration::from_millis(120);
    let mut last_sys = Instant::now();
    let mut frame_idx = 0usize;

    let res = loop {
        terminal.draw(|f| ui::draw(f, &telemetry, &logo, frame_idx))?;

        if event::poll(tick_rate)? {
            if let Event::Key(k) = event::read()? {
                if matches!(k.code, KeyCode::Char('q') | KeyCode::Esc) {
                    break Ok(());
                }
            }
        }

        if last_sys.elapsed() >= Duration::from_millis(1000) {
            telemetry.refresh();
            last_sys = Instant::now();
        }
        frame_idx = frame_idx.wrapping_add(1);
    };

    ratatui::restore();
    res
}