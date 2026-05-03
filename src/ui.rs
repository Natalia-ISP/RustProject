use ratatui::Frame;
use ratatui::style::{Color, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Borders, Paragraph};

use crate::maze::{Cell, Grid};

pub fn draw(f: &mut Frame, grid: &Grid) {
    let area = f.area();
    let block = Block::default().borders(Borders::ALL).title(" Лабиринт ");
    let inner = block.inner(area);
    f.render_widget(block, area);

    let mut lines: Vec<Line> = Vec::with_capacity(grid.height);
    for y in 0..grid.height {
        let mut spans: Vec<Span> = Vec::with_capacity(grid.width);
        for x in 0..grid.width {
            let (ch, color) = match grid.get(x, y) {
                Cell::Wall => ("██", Color::White),
                Cell::Empty => ("  ", Color::Black),
            };
            spans.push(Span::styled(ch, Style::default().fg(color)));
        }
        lines.push(Line::from(spans));
    }

    f.render_widget(Paragraph::new(lines), inner);
}
