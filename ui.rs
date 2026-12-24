use crate::{
    logos::{render_image_ansi, LogoSource},
    sys_info::Telemetry,
    theme::*,
};
use ansi_to_tui::IntoText as _;
use ratatui::{
    layout::{Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span, Text},
    widgets::{Block, BorderType, Borders, Cell, Paragraph, Row, Sparkline, Table},
    Frame,
};

pub fn draw(frame: &mut Frame, telemetry: &Telemetry, logo: &LogoSource, frame_idx: usize) {
    let area = frame.area();
    frame.render_widget(Block::default().style(Style::default().bg(BG_BASE)), area);

    let panes = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Percentage(46), Constraint::Percentage(54)])
        .split(area);

    draw_fastfetch_pane(frame, panes[0], telemetry, logo, frame_idx);
    draw_btop_pane(frame, panes[1], telemetry);
}

fn draw_fastfetch_pane(
    frame: &mut Frame,
    area: Rect,
    telemetry: &Telemetry,
    logo: &LogoSource,
    frame_idx: usize,
) {
    let outer = Block::default()
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(Style::default().fg(BORDER_DIM))
        .style(Style::default().bg(BG_SURFACE));
    let inner = outer.inner(area);
    frame.render_widget(outer, area);

    let cols = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Length(18), Constraint::Min(24)])
        .split(inner);

    let logo_widget = match logo {
        LogoSource::BuiltIn { color, art, .. } => Paragraph::new(*art)
            .style(Style::default().fg(*color).bg(BG_SURFACE))
            .block(Block::default().borders(Borders::NONE)),
        LogoSource::TextFile(path) => {
            let txt = std::fs::read_to_string(path).unwrap_or_default();
            Paragraph::new(txt).style(Style::default().fg(LAVENDER).bg(BG_SURFACE))
        }
        LogoSource::ImageFile(path) => {
            let text = render_image_ansi(path, cols[0].width.saturating_sub(1), cols[0].height)
                .and_then(|s| s.as_bytes().into_text().ok())
                .unwrap_or_else(|| Text::raw("Install chafa"));
            Paragraph::new(text)
        }
        LogoSource::VideoFrames { frames, .. } => {
            let p = &frames[frame_idx % frames.len()];
            let text = render_image_ansi(p, cols[0].width.saturating_sub(1), cols[0].height)
                .and_then(|s| s.as_bytes().into_text().ok())
                .unwrap_or_else(|| Text::raw("Install chafa + ffmpeg"));
            Paragraph::new(text)
        }
    };
    frame.render_widget(logo_widget, cols[0]);

    let right_rows = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Min(10), Constraint::Length(3)])
        .split(cols[1]);

    let ff = &telemetry.fastfetch;
    let (cpu_badge, cpu_color) = ff.cpu_vendor.badge();
    let (gpu_badge, gpu_color) = ff.gpu_vendor.badge();
    let cpu_label = format!("{cpu_badge} {}", ff.cpu_model);
    let gpu_label = format!("{gpu_badge} {}", ff.gpu_model);

    let table_rows = vec![
        kv_row("", "user", RED, &ff.user_host),
        kv_row("󰇅", "distro", GREEN, &ff.distro_id),
        kv_row("", "wm", TEAL, &ff.wm),
        kv_row("", "kernel", MAUVE, &ff.kernel),
        kv_row("󰅐", "uptime", BLUE, &ff.uptime),
        kv_row("", "shell", YELLOW, &ff.shell),
        kv_row("", "term", PEACH, &ff.terminal),
        kv_row("", "cpu", cpu_color, &cpu_label),
        kv_row("󰢮", "gpu", gpu_color, &gpu_label),
    ];

    let table = Table::new(table_rows, [Constraint::Length(14), Constraint::Min(12)])
        .block(
            Block::default()
                .borders(Borders::ALL)
                .border_type(BorderType::Rounded)
                .border_style(Style::default().fg(BORDER_DIM))
                .style(Style::default().bg(BG_SURFACE)),
        )
        .column_spacing(2);
    frame.render_widget(table, right_rows[0]);

    let mut swatch_spans = vec![Span::raw(" ")];
    for c in PALETTE_SWATCHES {
        swatch_spans.push(Span::styled("● ", Style::default().fg(c)));
    }
    let colors_box = Paragraph::new(Line::from(swatch_spans)).block(
        Block::default()
            .title(Span::styled("  colors ", Style::default().fg(FG_TEXT)))
            .borders(Borders::ALL)
            .border_type(BorderType::Rounded)
            .border_style(Style::default().fg(BORDER_DIM))
            .style(Style::default().bg(BG_SURFACE)),
    );
    frame.render_widget(colors_box, right_rows[1]);
}

fn kv_row<'a>(icon: &'a str, label: &'a str, color: Color, value: &'a str) -> Row<'a> {
    Row::new(vec![
        Cell::from(Line::from(vec![
            Span::styled(format!(" {icon} "), Style::default().fg(color)),
            Span::styled(label, Style::default().fg(color).add_modifier(Modifier::BOLD)),
        ])),
        Cell::from(Span::styled(value, Style::default().fg(FG_TEXT))),
    ])
}

fn draw_btop_pane(frame: &mut Frame, area: Rect, telemetry: &Telemetry) {
    let b = &telemetry.btop;
    let m = &b.mem;

    let sections = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Percentage(46),
            Constraint::Percentage(28),
            Constraint::Percentage(26),
        ])
        .split(area);

    let cpu_block = Block::default()
        .title(Span::styled(
            format!(" cpu  {:.1}% ", b.cpu_total),
            Style::default().fg(LAVENDER).add_modifier(Modifier::BOLD),
        ))
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(Style::default().fg(LAVENDER))
        .style(Style::default().bg(BG_SURFACE));
    let cpu_inner = cpu_block.inner(sections[0]);
    frame.render_widget(cpu_block, sections[0]);

    let cpu_parts = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(2),
            Constraint::Min(3),
            Constraint::Length(4),
        ])
        .split(cpu_inner);

    let total_bar = segmented_bar(b.cpu_total as f64 / 100.0, 24, LAVENDER);
    frame.render_widget(
        Paragraph::new(Line::from(vec![
            Span::styled("CPU ", Style::default().fg(FG_SUBTEXT)),
            total_bar,
            Span::styled(
                format!("  {:.1}%   LAV: {:.2} {:.2}", b.cpu_total, b.load_1m, b.load_5m),
                Style::default().fg(FG_TEXT),
            ),
        ])),
        cpu_parts[0],
    );

    let cols_per_row = 3;
    let mut core_lines = Vec::new();
    for chunk in b.cpu_cores.chunks(cols_per_row) {
        let mut spans = Vec::new();
        for (idx, usage) in chunk.iter().enumerate() {
            let core_num = core_lines.len() * cols_per_row + idx;
            let col = if *usage > 75.0 {
                RED
            } else if *usage > 40.0 {
                YELLOW
            } else {
                TEAL
            };
            spans.push(Span::styled(format!("C{core_num} "), Style::default().fg(FG_SUBTEXT)));
            spans.push(segmented_bar(*usage as f64 / 100.0, 6, col));
            spans.push(Span::styled(format!(" {usage:>2.0}%  "), Style::default().fg(col)));
        }
        core_lines.push(Line::from(spans));
    }
    frame.render_widget(Paragraph::new(core_lines), cpu_parts[1]);

    let history_vec: Vec<u64> = b.cpu_history.iter().copied().collect();
    frame.render_widget(
        Sparkline::default()
            .data(&history_vec)
            .max(100)
            .style(Style::default().fg(MAUVE)),
        cpu_parts[2],
    );

    let mem_block = Block::default()
        .title(Span::styled(
            format!(" mem  ({} {}) ", m.mem_type, m.mem_speed_mts),
            Style::default().fg(MAUVE).add_modifier(Modifier::BOLD),
        ))
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(Style::default().fg(MAUVE))
        .style(Style::default().bg(BG_SURFACE));
    let mem_inner = mem_block.inner(sections[1]);
    frame.render_widget(mem_block, sections[1]);

    let ram_ratio = (m.ram_used_gib / m.ram_total_gib).clamp(0.0, 1.0);
    let avail_ratio = (m.ram_available_gib / m.ram_total_gib).clamp(0.0, 1.0);
    let mem_lines = vec![
        Line::from(vec![
            Span::styled("Total: ", Style::default().fg(FG_SUBTEXT)),
            Span::styled(format!("{:.1} GiB", m.ram_total_gib), Style::default().fg(FG_TEXT)),
        ]),
        Line::from(vec![
            Span::styled("Used:  ", Style::default().fg(RED)),
            segmented_bar(ram_ratio, 18, RED),
            Span::styled(format!("  {:.2} GiB", m.ram_used_gib), Style::default().fg(FG_TEXT)),
        ]),
        Line::from(vec![
            Span::styled("Avail: ", Style::default().fg(GREEN)),
            segmented_bar(avail_ratio, 18, GREEN),
            Span::styled(format!("  {:.2} GiB", m.ram_available_gib), Style::default().fg(FG_TEXT)),
        ]),
    ];
    frame.render_widget(Paragraph::new(mem_lines), mem_inner);

    let swap_block = Block::default()
        .title(Span::styled(
            " swap & load ",
            Style::default().fg(GREEN).add_modifier(Modifier::BOLD),
        ))
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(Style::default().fg(GREEN))
        .style(Style::default().bg(BG_SURFACE));
    let swap_inner = swap_block.inner(sections[2]);
    frame.render_widget(swap_block, sections[2]);

    let swap_ratio = if m.swap_total_gib > 0.0 {
        (m.swap_used_gib / m.swap_total_gib).clamp(0.0, 1.0)
    } else {
        0.0
    };
    let swap_lines = vec![
        Line::from(vec![
            Span::styled("Swap:  ", Style::default().fg(TEAL)),
            segmented_bar(swap_ratio, 18, TEAL),
            Span::styled(
                format!("  {:.1} / {:.1} GiB", m.swap_used_gib, m.swap_total_gib),
                Style::default().fg(FG_TEXT),
            ),
        ]),
        Line::from(Span::styled(
            format!("Load avg: {:.2}  {:.2}  {:.2}   [q/Esc quit]", b.load_1m, b.load_5m, b.load_15m),
            Style::default().fg(FG_SUBTEXT),
        )),
    ];
    frame.render_widget(Paragraph::new(swap_lines), swap_inner);
}

fn segmented_bar(ratio: f64, segments: usize, active_color: Color) -> Span<'static> {
    let clamped = ratio.clamp(0.0, 1.0);
    let filled = (clamped * segments as f64).round() as usize;
    let bar = format!(
        "{}{}",
        "■".repeat(filled),
        "□".repeat(segments.saturating_sub(filled))
    );
    Span::styled(bar, Style::default().fg(active_color))
}