use rand::seq::SliceRandom;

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
