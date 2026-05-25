use rand::seq::SliceRandom;
use std::collections::VecDeque;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Cell {
    Empty,
    Wall,
}

pub struct Grid {
    pub width: usize,
    pub height: usize,
    pub cells: Vec<Cell>,
}

impl Grid {
    pub fn new(width: usize, height: usize) -> Self {
        let mut grid = Self {
            width,
            height,
            cells: vec![Cell::Wall; width * height],
        };
        grid.generate();
        grid
    }

    pub fn idx(&self, x: usize, y: usize) -> usize {
        y * self.width + x
    }

    pub fn get(&self, x: usize, y: usize) -> Cell {
        self.cells[self.idx(x, y)]
    }

    pub fn toggle(&mut self, x: usize, y: usize) {
        let i = self.idx(x, y);
        self.cells[i] = match self.cells[i] {
            Cell::Wall => Cell::Empty,
            Cell::Empty => Cell::Wall,
        };
    }

    pub fn set_empty(&mut self, x: usize, y: usize) {
        let i = self.idx(x, y);
        self.cells[i] = Cell::Empty;
    }

    pub fn has_path(&self, start: u32, goal: u32) -> bool {
        if self.cells[start as usize] == Cell::Wall || self.cells[goal as usize] == Cell::Wall {
            return false;
        }
        let w = self.width;
        let mut visited = vec![false; self.cells.len()];
        visited[start as usize] = true;
        let mut q: VecDeque<u32> = VecDeque::new();
        q.push_back(start);
        while let Some(u) = q.pop_front() {
            if u == goal { return true; }
            let cx = (u as usize) % w;
            let cy = (u as usize) / w;
            for (dx, dy) in [(0i32, -1), (1, 0), (0, 1), (-1, 0)] {
                let nx = cx as i32 + dx;
                let ny = cy as i32 + dy;
                if nx < 0 || ny < 0 || nx as usize >= self.width || ny as usize >= self.height {
                    continue;
                }
                let ni = (ny as usize) * w + nx as usize;
                if visited[ni] || self.cells[ni] == Cell::Wall { continue; }
                visited[ni] = true;
                q.push_back(ni as u32);
            }
        }
        false
    }

    pub fn load_from_file(path: &str) -> std::io::Result<Self> {
        let data = std::fs::read_to_string(path)?;
        let lines: Vec<&str> = data.lines().filter(|l| !l.is_empty()).collect();
        if lines.is_empty() {
            return Err(std::io::Error::new(std::io::ErrorKind::InvalidData, "пустой файл"));
        }
        let width = lines.iter().map(|l| l.chars().count()).max().unwrap_or(0);
        let height = lines.len();
        if width < 3 || height < 3 {
            return Err(std::io::Error::new(std::io::ErrorKind::InvalidData, "слишком маленький лабиринт"));
        }
        let mut cells = Vec::with_capacity(width * height);
        for line in &lines {
            let mut count = 0;
            for ch in line.chars() {
                let cell = match ch {
                    '#' | '1' => Cell::Wall,
                    _ => Cell::Empty,
                };
                cells.push(cell);
                count += 1;
            }
            while count < width { cells.push(Cell::Wall); count += 1; }
        }
        Ok(Self { width, height, cells })
    }

    pub fn generate(&mut self) {
        for c in self.cells.iter_mut() {
            *c = Cell::Wall;
        }
        let mut rng = rand::thread_rng();
        let start = (1usize, 1usize);
        let idx = self.idx(start.0, start.1);
        self.cells[idx] = Cell::Empty;

        let mut stack: Vec<(usize, usize)> = Vec::with_capacity(self.width * self.height / 2);
        stack.push(start);

        let dirs: [(i32, i32); 4] = [(0, -2), (2, 0), (0, 2), (-2, 0)];

        while let Some(&(x, y)) = stack.last() {
            let mut options: Vec<(usize, usize, usize, usize)> = Vec::with_capacity(4);
            for &(dx, dy) in &dirs {
                let nx = x as i32 + dx;
                let ny = y as i32 + dy;
                if nx <= 0 || ny <= 0 {
                    continue;
                }
                let nx = nx as usize;
                let ny = ny as usize;
                if nx + 1 >= self.width || ny + 1 >= self.height {
                    continue;
                }
                if self.cells[self.idx(nx, ny)] == Cell::Wall {
                    let wx = (x + nx) / 2;
                    let wy = (y + ny) / 2;
                    options.push((nx, ny, wx, wy));
                }
            }

            if options.is_empty() {
                stack.pop();
            } else {
                let &(nx, ny, wx, wy) = options.choose(&mut rng).unwrap();
                let wi = self.idx(wx, wy);
                let ni = self.idx(nx, ny);
                self.cells[wi] = Cell::Empty;
                self.cells[ni] = Cell::Empty;
                stack.push((nx, ny));
            }
        }
    }
}
