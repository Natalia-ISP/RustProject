use ratatui::layout::{Constraint, Direction, Layout};
use ratatui::style::{Color, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Borders, Paragraph};
use ratatui::Frame;

use crate::maze::{Cell, Grid};
use crate::pathfind::{Algo, SearchResult};

pub fn draw(
    f: &mut Frame,
    grid: &Grid,
    result: &SearchResult,
    start: u32,
    goal: u32,
    algo: Algo,
) {
    let chunks = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Length(grid.width as u16 * 2 + 2),
            Constraint::Min(20),
        ])
        .split(f.area());

    draw_maze(f, chunks[0], grid, &result.path, start, goal);
    draw_info(f, chunks[1], result, algo);
}

fn draw_maze(
    f: &mut Frame,
    area: ratatui::layout::Rect,
    grid: &Grid,
    path: &[u32],
    start: u32,
    goal: u32,
) {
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

fn draw_info(f: &mut Frame, area: ratatui::layout::Rect, result: &SearchResult, algo: Algo) {
    let block = Block::default().borders(Borders::ALL).title(" Инфо ");
    let path_len = if result.path.is_empty() {
        0
    } else {
        result.path.len() - 1
    };
    let lines = vec![
        Line::from(vec![
            Span::raw("Алгоритм: "),
            Span::styled(algo.name(), Style::default().fg(Color::Cyan)),
        ]),
        Line::from(format!("Посещено узлов: {}", result.nodes_visited)),
        Line::from(format!("Длина пути:     {}", path_len)),
        Line::from(format!("Время (мкс):    {}", result.elapsed.as_micros())),
        Line::from(""),
        Line::from("Управление:"),
        Line::from("  1 / 2  — A* / BFS"),
        Line::from("  r      — новый лабиринт"),
        Line::from("  q      — выход"),
    ];
    f.render_widget(Paragraph::new(lines).block(block), area);
}
