mod maze;
mod pathfind;
mod ui; 

use std::collections::HashSet;
use std::io;
use std::time::{Duration, Instant};

use crossterm::event::{self, Event, KeyCode};
use crossterm::execute;
use crossterm::terminal::{
    disable_raw_mode, enable_raw_mode,
    EnterAlternateScreen, LeaveAlternateScreen,
};

use rand::Rng;

use ratatui::backend::CrosstermBackend;
use ratatui::Terminal;

use crate::maze::Grid;
use crate::pathfind::{search, Algo, SearchResult};
use crate::ui::{Stats, View};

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
    let mut width  = 41usize;
    let mut height = 21usize;

    let mut grid = Grid::new(width, height);

    let mut start = (1 * width + 1) as u32;
    let mut goal  = ((height - 2) * width + (width - 2)) as u32;

    let mut algo = Algo::AStar;
    let mut result: SearchResult = search(&grid, start, goal, algo);

    let mut cx = 3usize;
    let mut cy = 1usize;

    let mut dirty = false;
    let mut paused = false;
    let mut interval = Duration::from_millis(500);
    let mut last_tick = Instant::now();
    let mut rng = rand::thread_rng();

    let mut mode_cursor = false;
    let mut message: String = String::new();

    let sim_start = Instant::now(); 
    let mut replans: u32 = 0;
    let mut path_changes: u32 = 0;
    let mut valid_ticks: u32 = 0; 
    let mut total_ticks: u32 = 0; 
    let mut dead_ends: usize = result.nodes_visited.saturating_sub(result.path.len());
    let mut prev_path: Vec<u32> = result.path.clone();

    loop {
        total_ticks += 1;
        if !result.path.is_empty() { valid_ticks += 1; }

        let validity_pct = if total_ticks > 0 {
            (valid_ticks as f32) * 100.0 / (total_ticks as f32)
        } else { 0.0 };
        let elapsed_sec = sim_start.elapsed().as_secs_f32();

        let stats = Stats {
            replans,
            path_changes,
            validity_pct,
            dead_ends,
            elapsed_sec,
            mode_cursor,
        };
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
            stats: &stats,
            message: &message,
        };
        terminal.draw(|f| ui::draw(f, &view))?;

        if event::poll(Duration::from_millis(50))? {
            if let Event::Key(key) = event::read()? {
                match key.code {
                    KeyCode::Char('q') | KeyCode::Esc => break,

                    KeyCode::Char('r') => {
                        grid = Grid::new(width, height);
                        start = (1 * width + 1) as u32;
                        goal  = ((height - 2) * width + (width - 2)) as u32;
                        message.clear();
                        dirty = true;
                    }

                    KeyCode::Char('1') => { algo = Algo::AStar; dirty = true; }
                    KeyCode::Char('2') => { algo = Algo::DStar; dirty = true; }

                    KeyCode::Up    => { if cy > 0 { cy -= 1; } }
                    KeyCode::Down  => { if cy + 1 < height { cy += 1; } }
                    KeyCode::Left  => { if cx > 0 { cx -= 1; } }
                    KeyCode::Right => { if cx + 1 < width { cx += 1; } }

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

                    KeyCode::Char('n') => {
                        mode_cursor = !mode_cursor;
                    }

                    KeyCode::Char('l') => {
                        match Grid::load_from_file("maze.txt") {
                            Ok(new_grid) => {
                                grid = new_grid;
                                width  = grid.width;
                                height = grid.height;
                                grid.set_empty(1, 1);
                                grid.set_empty(width - 2, height - 2);
                                start = (1 * width + 1) as u32;
                                goal  = ((height - 2) * width + (width - 2)) as u32;
                                cx = 1; cy = 1;
                                message = "Загружено: maze.txt".to_string();
                                dirty = true;
                            }
                            Err(e) => {
                                message = format!("Ошибка загрузки maze.txt: {}", e);
                            }
                        }
                    }

                    _ => {}
                }
            }
        }

        if !paused && last_tick.elapsed() >= interval {
            let on_path: HashSet<u32> = result.path.iter().copied().collect();
            let sx = (start as usize) % width;
            let sy = (start as usize) / width;
            let gx = (goal as usize) % width;
            let gy = (goal as usize) / width;

            let mut changed = 0;
            for _ in 0..12 {
                if changed >= 2 { break; }

                let (x, y) = if mode_cursor {
                    let dx = rng.gen_range(-3i32..=3);
                    let dy = rng.gen_range(-3i32..=3);
                    let x = (cx as i32 + dx).clamp(1, width as i32 - 2) as usize;
                    let y = (cy as i32 + dy).clamp(1, height as i32 - 2) as usize;
                    (x, y)
                } else {
                    (rng.gen_range(1..width - 1), rng.gen_range(1..height - 1))
                };

                let idx = (y * width + x) as u32;
                if idx == start || idx == goal { continue; }
                if on_path.contains(&idx) { continue; }
                let dxs = (x as i32 - sx as i32).abs() + (y as i32 - sy as i32).abs();
                let dxg = (x as i32 - gx as i32).abs() + (y as i32 - gy as i32).abs();
                if dxs <= 1 || dxg <= 1 { continue; }

                grid.toggle(x, y);
                if !grid.has_path(start, goal) {
                    grid.toggle(x, y);
                    continue;
                }
                changed += 1;
            }

            if changed > 0 { dirty = true; }
            last_tick = Instant::now();
        }

        if dirty {
            result = search(&grid, start, goal, algo);
            replans += 1;
            if result.path != prev_path { path_changes += 1; }
            dead_ends = result.nodes_visited.saturating_sub(result.path.len());
            prev_path = result.path.clone();
            dirty = false;
        }
    }

    Ok(())
}
