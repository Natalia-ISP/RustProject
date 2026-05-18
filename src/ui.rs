use ratatui::layout::{Constraint, Direction, Layout, Rect};
use ratatui::style::{Color, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Borders, Paragraph};
use ratatui::Frame;

use crate::maze::{Cell, Grid};
use crate::pathfind::{Algo, SearchResult};

pub struct View<'a> {
    pub grid: &'a Grid,
    pub result: &'a SearchResult,
    pub start: u32,
    pub goal: u32,
    pub algo: Algo,
    pub cursor_x: usize,
    pub cursor_y: usize,
    pub paused: bool,
    pub interval_ms: u64,
}

pub fn draw(f: &mut Frame, v: &View) {
    let chunks = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Length(v.grid.width as u16 * 2 + 2),
            Constraint::Min(20),
        ])
        .split(f.area());

    draw_maze(f, chunks[0], v);
    draw_info(f, chunks[1], v);
}

fn draw_maze(f: &mut Frame, area: Rect, v: &View) {
    let block = Block::default().borders(Borders::ALL).title(" Лабиринт ");
    let inner = block.inner(area);
    f.render_widget(block, area);

    let w = v.grid.width as u32;
    let mut on_path = vec![false; v.grid.cells.len()];
    for &i in &v.result.path {
        on_path[i as usize] = true;
    }
    let cursor_idx = (v.cursor_y as u32) * w + v.cursor_x as u32;

    let mut lines: Vec<Line> = Vec::with_capacity(v.grid.height);
    for y in 0..v.grid.height {
        let mut spans: Vec<Span> = Vec::with_capacity(v.grid.width);
        for x in 0..v.grid.width {
            let idx = (y as u32) * w + x as u32;
            let mut style = Style::default();
            let ch;
            if idx == v.start {
                style = style.fg(Color::Green);
                ch = "██";
            } else if idx == v.goal {
                style = style.fg(Color::Red);
                ch = "██";
            } else if on_path[idx as usize] {
                style = style.fg(Color::Yellow);
                ch = "██";
            } else {
                match v.grid.get(x, y) {
                    Cell::Wall => {
                        style = style.fg(Color::White);
                        ch = "██";
                    }
                    Cell::Empty => {
                        ch = "  ";
                    }
                }
            }
            if idx == cursor_idx {
                style = style.bg(Color::DarkGray);
            }
            spans.push(Span::styled(ch, style));
        }
        lines.push(Line::from(spans));
    }

    f.render_widget(Paragraph::new(lines), inner);
}

fn draw_info(f: &mut Frame, area: Rect, v: &View) {
    let block = Block::default().borders(Borders::ALL).title(" Инфо ");
    let path_len = if v.result.path.is_empty() {
        0
    } else {
        v.result.path.len() - 1
    };
    let path_color = if v.result.path.is_empty() {
        Color::Red
    } else {
        Color::White
    };
    let path_text = if v.result.path.is_empty() {
        "нет пути".to_string()
    } else {
        path_len.to_string()
    };
    let status = if v.paused { "пауза" } else { "идёт" };
    let status_color = if v.paused { Color::Yellow } else { Color::Green };
    let lines = vec![
        Line::from(vec![
            Span::raw("Алгоритм: "),
            Span::styled(v.algo.name(), Style::default().fg(Color::Cyan)),
        ]),
        Line::from(format!("Посещено узлов: {}", v.result.nodes_visited)),
        Line::from(vec![
            Span::raw("Длина пути:     "),
            Span::styled(path_text, Style::default().fg(path_color)),
        ]),
        Line::from(format!("Время (мкс):    {}", v.result.elapsed.as_micros())),
        Line::from(""),
        Line::from(vec![
            Span::raw("Динамика: "),
            Span::styled(status, Style::default().fg(status_color)),
        ]),
        Line::from(format!("Интервал (мс):  {}", v.interval_ms)),
        Line::from(""),
        Line::from("Управление:"),
        Line::from("  стрелки — курсор"),
        Line::from("  Space   — стена"),
        Line::from("  s / g   — старт/финиш"),
        Line::from("  1 / 2   — A* / BFS"),
        Line::from("  r       — новый лабиринт"),
        Line::from("  p       — пауза"),
        Line::from("  + / -   — скорость"),
        Line::from("  q       — выход"),
    ];
    f.render_widget(Paragraph::new(lines).block(block), area);
}
