use ratatui::Frame;
use ratatui::style::{Color, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Borders, Paragraph};

use crate::maze::{Cell, Grid};

pub fn draw(f: &mut Frame, grid: &Grid, path: &[u32], start: u32, goal: u32) {
    let area = f.area();
    let block = Block::default().borders(Borders::ALL).title(" Лабиринт ");
    let inner = block.inner(area);
    f.render_widget(block, area);

    let w = grid.width as u32;
    let mut on_path = vec![false; grid.cells.len()];
    for &i in path {
        on_path[i as usize] = true;
    }

    let mut lines: Vec<Line> = Vec::with_capacity(grid.height);
    for y in 0..grid.height {
        let mut spans: Vec<Span> = Vec::with_capacity(grid.width);
        for x in 0..grid.width {
            let idx = (y as u32) * w + x as u32;
            let span = if idx == start {
                Span::styled("██", Style::default().fg(Color::Green))
            } else if idx == goal {
                Span::styled("██", Style::default().fg(Color::Red))
            } else if on_path[idx as usize] {
                Span::styled("██", Style::default().fg(Color::Yellow))
            } else {
                match grid.get(x, y) {
                    Cell::Wall => Span::styled("██", Style::default().fg(Color::White)),
                    Cell::Empty => Span::raw("  "),
                }
            };
            spans.push(span);
        }
        lines.push(Line::from(spans));
    }

    f.render_widget(Paragraph::new(lines), inner);
}
