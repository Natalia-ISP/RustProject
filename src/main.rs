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
use crate::pathfind::{astar, SearchResult};

fn main() -> io::Result<()> {
    enable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen)?;
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;

    let width = 41usize;
    let height = 21usize;
    let mut grid = Grid::new(width, height);

    let start = (1 * width + 1) as u32;
    let goal = ((height - 2) * width + (width - 2)) as u32;
    let mut result: SearchResult = astar(&grid, start, goal);

    loop {
        terminal.draw(|f| ui::draw(f, &grid, &result.path, start, goal))?;

        if event::poll(Duration::from_millis(100))? {
            if let Event::Key(key) = event::read()? {
                match key.code {
                    KeyCode::Char('q') | KeyCode::Esc => break,
                    KeyCode::Char('r') => {
                        grid.generate();
                        result = astar(&grid, start, goal);
                    }
                    _ => {}
                }
            }
        }
    }

    disable_raw_mode()?;
    execute!(io::stdout(), LeaveAlternateScreen)?;
    Ok(())
}
