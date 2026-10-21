use crate::core::engine::Engine;
use crate::utils::fence::FenceSide;
use ratatui::{
    layout::Rect,
    style::{Color, Modifier, Style},
    text::{Line as TextLine, Span},
    widgets::Paragraph,
    Frame,
};

pub fn draw_footer(f: &mut Frame, area: Rect, e: &Engine, tick_rate: u64) {
    let fen = e.fence();
    let play_state = if e.is_paused() { "⏸ PAUSED " } else { "▶ RUNNING" };
    let play_color = if e.is_paused() { Color::Yellow } else { Color::LightGreen };

    let mut footer_content = vec![
        Span::styled(play_state, Style::default().fg(play_color).add_modifier(Modifier::BOLD)),
        Span::styled(" | ", Style::default().fg(Color::DarkGray)),
        Span::styled(format!("TICKS: {:0>6}", e.tick_count()), Style::default().fg(Color::Cyan)),
        Span::styled(" | ", Style::default().fg(Color::DarkGray)),
        Span::styled(format!("ENTITIES: {:0>3}", e.entities().len()), Style::default().fg(Color::Magenta)),
        Span::styled(" | ", Style::default().fg(Color::DarkGray)),
        Span::styled(format!("SPEED: {}ms/T ", tick_rate), Style::default().fg(Color::White)),
        Span::styled(" || ", Style::default().fg(Color::DarkGray)),
        Span::styled("FENCE [1-4, 5=All]: ", Style::default().fg(Color::Blue)),
    ];

    for (side, active_lbl, idle_lbl) in [
        (FenceSide::Top, "[T]", " T "),
        (FenceSide::Bottom, "[B]", " B "),
        (FenceSide::Left, "[L]", " L "),
        (FenceSide::Right, "[R]", " R "),
    ] {
        let active = fen.is_active(side);
        let color = if active { Color::LightCyan } else { Color::DarkGray };
        let modifier = if active { Modifier::BOLD | Modifier::REVERSED } else { Modifier::empty() };
        footer_content.push(Span::styled(
            if active { active_lbl } else { idle_lbl },
            Style::default().fg(color).add_modifier(modifier),
        ));
    }

    footer_content.push(Span::styled(" || ", Style::default().fg(Color::DarkGray)));
    footer_content.push(Span::styled("[Q]uit ", Style::default().fg(Color::LightRed)));
    footer_content.push(Span::styled("[SPC]Pause ", Style::default().fg(Color::White)));
    footer_content.push(Span::styled("[R]eset ", Style::default().fg(Color::White)));
    footer_content.push(Span::styled("[←/→]Scrub ", Style::default().fg(Color::White)));
    footer_content.push(Span::styled("[↑/↓]Speed", Style::default().fg(Color::White)));

    let footer = Paragraph::new(TextLine::from(footer_content)).style(Style::default().bg(Color::Black));
    f.render_widget(footer, area);
}
