mod maze;
mod pathfind;
mod ui;

use std::io;
use std::time::Duration;

use crossterm::event::{self, Event, KeyCode};
use crossterm::execute;
use crossterm::terminal::{
    disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen,
};
use ratatui::backend::CrosstermBackend;
use ratatui::Terminal;

use crate::maze::Grid;
use crate::pathfind::{search, Algo, SearchResult};
use crate::ui::View;

fn main() -> io::Result<()> {
    enable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen)?;
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;

    let width = 41usize;
    let height = 21usize;
    let mut grid = Grid::new(width, height);

    let mut start = (1 * width + 1) as u32;
    let mut goal = ((height - 2) * width + (width - 2)) as u32;
    let mut algo = Algo::AStar;
    let mut result: SearchResult = search(&grid, start, goal, algo);

    let mut cx = 1usize;
    let mut cy = 1usize;
    let mut dirty = false;

    loop {
        let view = View {
            grid: &grid,
            result: &result,
            start,
            goal,
            algo,
            cursor_x: cx,
            cursor_y: cy,
        };
        terminal.draw(|f| ui::draw(f, &view))?;

        if event::poll(Duration::from_millis(100))? {
            if let Event::Key(key) = event::read()? {
                match key.code {
                    KeyCode::Char('q') | KeyCode::Esc => break,
                    KeyCode::Char('r') => {
                        grid.generate();
                        dirty = true;
                    }
                    KeyCode::Char('1') => {
                        algo = Algo::AStar;
                        dirty = true;
                    }
                    KeyCode::Char('2') => {
                        algo = Algo::Bfs;
                        dirty = true;
                    }
                    KeyCode::Up => {
                        if cy > 0 {
                            cy -= 1;
                        }
                    }
                    KeyCode::Down => {
                        if cy + 1 < height {
                            cy += 1;
                        }
                    }
                    KeyCode::Left => {
                        if cx > 0 {
                            cx -= 1;
                        }
                    }
                    KeyCode::Right => {
                        if cx + 1 < width {
                            cx += 1;
                        }
                    }
                    KeyCode::Char(' ') => {
                        let idx = (cy * width + cx) as u32;
                        if idx != start && idx != goal {
                            grid.toggle(cx, cy);
                            dirty = true;
                        }
                    }
                    KeyCode::Char('s') => {
                        grid.set_empty(cx, cy);
                        start = (cy * width + cx) as u32;
                        dirty = true;
                    }
                    KeyCode::Char('g') => {
                        grid.set_empty(cx, cy);
                        goal = (cy * width + cx) as u32;
                        dirty = true;
                    }
                    _ => {}
                }
            }
        }

        if dirty {
            result = search(&grid, start, goal, algo);
            dirty = false;
        }
    }

    disable_raw_mode()?;
    execute!(io::stdout(), LeaveAlternateScreen)?;
    Ok(())
}
