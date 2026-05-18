mod maze;
mod pathfind;
mod ui;

use std::io;
use std::time::{Duration, Instant};

use crossterm::event::{self, Event, KeyCode};
use crossterm::execute;
use crossterm::terminal::{
    disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen,
};
use rand::Rng;
use ratatui::backend::CrosstermBackend;
use ratatui::Terminal;

use crate::maze::Grid;
use crate::pathfind::{search, Algo, SearchResult};
use crate::ui::View;

type Term = Terminal<CrosstermBackend<io::Stdout>>;

fn setup_terminal() -> io::Result<Term> {
    enable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen)?;
    Terminal::new(CrosstermBackend::new(stdout))
}

fn restore_terminal() -> io::Result<()> {
    disable_raw_mode()?;
    execute!(io::stdout(), LeaveAlternateScreen)?;
    Ok(())
}

fn install_panic_hook() {
    let prev = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        let _ = restore_terminal();
        prev(info);
    }));
}

fn main() -> io::Result<()> {
    install_panic_hook();
    let mut terminal = setup_terminal()?;
    let res = run(&mut terminal);
    restore_terminal()?;
    res
}

fn run(terminal: &mut Term) -> io::Result<()> {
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

    let mut paused = false;
    let mut interval = Duration::from_millis(500);
    let mut last_tick = Instant::now();
    let mut rng = rand::thread_rng();

    loop {
        let view = View {
            grid: &grid,
            result: &result,
            start,
            goal,
            algo,
            cursor_x: cx,
            cursor_y: cy,
            paused,
            interval_ms: interval.as_millis() as u64,
        };
        terminal.draw(|f| ui::draw(f, &view))?;

        if event::poll(Duration::from_millis(50))? {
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
                    KeyCode::Char('p') => {
                        paused = !paused;
                        last_tick = Instant::now();
                    }
                    KeyCode::Char('+') | KeyCode::Char('=') => {
                        let ms = (interval.as_millis() as u64 / 2).max(50);
                        interval = Duration::from_millis(ms);
                    }
                    KeyCode::Char('-') => {
                        let ms = (interval.as_millis() as u64 * 2).min(5000);
                        interval = Duration::from_millis(ms);
                    }
                    _ => {}
                }
            }
        }

        if !paused && last_tick.elapsed() >= interval {
            let sx = (start as usize) % width;
            let sy = (start as usize) / width;
            let gx = (goal as usize) % width;
            let gy = (goal as usize) / width;
            let mut changed = 0;
            for _ in 0..8 {
                if changed >= 2 {
                    break;
                }
                let x = rng.gen_range(1..width - 1);
                let y = rng.gen_range(1..height - 1);
                let dxs = (x as i32 - sx as i32).abs() + (y as i32 - sy as i32).abs();
                let dxg = (x as i32 - gx as i32).abs() + (y as i32 - gy as i32).abs();
                if dxs <= 1 || dxg <= 1 {
                    continue;
                }
                grid.toggle(x, y);
                changed += 1;
            }
            if changed > 0 {
                dirty = true;
            }
            last_tick = Instant::now();
        }

        if dirty {
            result = search(&grid, start, goal, algo);
            dirty = false;
        }
    }

    Ok(())
}
