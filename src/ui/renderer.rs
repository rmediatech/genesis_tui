use crate::core::engine::Engine;
use crate::ui::footer::draw_footer;
use crate::utils::fence::FenceSide;
use ratatui::{
    layout::{Constraint, Direction, Layout},
    style::{Color, Modifier, Style},
    text::Span,
    widgets::{
        canvas::{Canvas, Circle, Line as CanvasLine},
        Block, BorderType, Borders,
    },
    Frame,
};

pub struct Renderer;

impl Renderer {
    pub fn new() -> Self {
        Self
    }

    pub fn draw(&self, f: &mut Frame, e: &Engine, tick_rate: u64) {
        let size = f.area();
        let chunks = Layout::default()
            .direction(Direction::Vertical)
            .margin(0)
            .constraints([Constraint::Min(0), Constraint::Length(1)])
            .split(size);

        let fen = e.fence();
        let mut active_borders = Borders::NONE;
        if fen.is_active(FenceSide::Top) { active_borders |= Borders::TOP; }
        if fen.is_active(FenceSide::Bottom) { active_borders |= Borders::BOTTOM; }
        if fen.is_active(FenceSide::Left) { active_borders |= Borders::LEFT; }
        if fen.is_active(FenceSide::Right) { active_borders |= Borders::RIGHT; }

        let any_active = active_borders != Borders::NONE;
        let tick = e.tick_count() as usize;
        let mut border_color = Color::DarkGray;
        let mut title = " AetherFlux NexusPipe • TUI Interactive Console ";

        if any_active {
            let cycle = tick % 10;
            border_color = match cycle {
                0..=2 => Color::Magenta,
                3..=5 => Color::Cyan,
                6..=7 => Color::White,
                _ => Color::LightBlue,
            };
            title = " ⚡ [HIGH VOLTAGE] AetherFlux NexusPipe ⚡ ";
        }

        let main_block = Block::default()
            .borders(Borders::ALL)
            .border_type(if any_active { BorderType::Double } else { BorderType::Plain })
            .border_style(Style::default().fg(Color::DarkGray))
            .title(Span::styled(
                title,
                Style::default().fg(if any_active { border_color } else { Color::White }),
            ));

        let c = Canvas::default()
            .block(main_block)
            .x_bounds([0.0, e.grid().width() as f64])
            .y_bounds([0.0, e.grid().height() as f64])
            .paint(|ctx| {
                let current_tick = e.tick_count() as usize;
                let f_obj = e.fence();
                let gw = e.grid().width() as f64;
                let gh = e.grid().height() as f64;

                let cycle = current_tick % 10;
                let hot_color = match cycle {
                    0..=3 => Color::Magenta,
                    4..=6 => Color::Cyan,
                    _ => Color::White,
                };

                if f_obj.is_active(FenceSide::Bottom) {
                    ctx.draw(&CanvasLine { x1: 0.0, y1: 0.0, x2: gw, y2: 0.0, color: hot_color });
                    ctx.draw(&CanvasLine { x1: 0.0, y1: 1.0, x2: gw, y2: 1.0, color: Color::Yellow });
                }
                if f_obj.is_active(FenceSide::Top) {
                    ctx.draw(&CanvasLine { x1: 0.0, y1: gh, x2: gw, y2: gh, color: hot_color });
                    ctx.draw(&CanvasLine { x1: 0.0, y1: gh - 1.0, x2: gw, y2: gh - 1.0, color: Color::Yellow });
                }
                if f_obj.is_active(FenceSide::Left) {
                    ctx.draw(&CanvasLine { x1: 0.0, y1: 0.0, x2: 0.0, y2: gh, color: hot_color });
                    ctx.draw(&CanvasLine { x1: 1.0, y1: 0.0, x2: 1.0, y2: gh, color: Color::Yellow });
                }
                if f_obj.is_active(FenceSide::Right) {
                    ctx.draw(&CanvasLine { x1: gw, y1: 0.0, x2: gw, y2: gh, color: hot_color });
                    ctx.draw(&CanvasLine { x1: gw - 1.0, y1: 0.0, x2: gw - 1.0, y2: gh, color: Color::Yellow });
                }

                for s in e.singularities() {
                    let s_char = match current_tick % 5 {
                        0 => "+",
                        1 => "*",
                        2 => "o",
                        _ => "O",
                    };
                    ctx.print(
                        s.position.x as f64,
                        s.position.y as f64,
                        Span::styled(s_char, Style::default().fg(Color::DarkGray).add_modifier(Modifier::BOLD)),
                    );
                }

                for ping in e.radar_pings() {
                    let radius = ping.current_radius(current_tick) as f64;
                    if radius > 0.0 {
                        ctx.draw(&Circle {
                            x: ping.position.x as f64,
                            y: ping.position.y as f64,
                            radius,
                            color: Color::Green,
                        });
                    }
                }

                for ent in e.entities() {
                    let trail_len = ent.trail().len();
                    for (i, t_pos) in ent.trail().iter().enumerate() {
                        let intensity = (i as f32 / trail_len as f32).max(0.1);
                        let color = Color::Rgb(0, (255.0 * intensity) as u8, (200.0 * intensity) as u8);
                        ctx.print(t_pos.x as f64, t_pos.y as f64, Span::styled(".", Style::default().fg(color)));
                    }
                    let mut render_char = ent.shape_char();
                    let base_c = ent.base_color();
                    let mut render_color = Color::Rgb(base_c.x as u8, base_c.y as u8, base_c.z as u8);

                    if let Some((frame, color)) = ent.get_render_effect(current_tick) {
                        render_char = frame;
                        render_color = Color::Rgb(color.x as u8, color.y as u8, color.z as u8);
                    }

                    ctx.print(
                        ent.position().x as f64,
                        ent.position().y as f64,
                        Span::styled(render_char, Style::default().fg(render_color)),
                    );
                }
            });

        f.render_widget(c, chunks[0]);
        draw_footer(f, chunks[1], e, tick_rate);
    }
}
