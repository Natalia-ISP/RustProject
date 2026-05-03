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
        let mut cells = vec![Cell::Empty; width * height];
        for x in 0..width {
            cells[x] = Cell::Wall;
            cells[(height - 1) * width + x] = Cell::Wall;
        }
        for y in 0..height {
            cells[y * width] = Cell::Wall;
            cells[y * width + (width - 1)] = Cell::Wall;
        }
        let mid = height / 2;
        for x in 2..(width - 2) {
            cells[mid * width + x] = Cell::Wall;
        }
        cells[mid * width + width / 2] = Cell::Empty;
        Self { width, height, cells }
    }

    pub fn idx(&self, x: usize, y: usize) -> usize {
        y * self.width + x
    }

    pub fn get(&self, x: usize, y: usize) -> Cell {
        self.cells[self.idx(x, y)]
    }
}
