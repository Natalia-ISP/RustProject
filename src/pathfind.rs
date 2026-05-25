use std::cmp::Reverse;

use std::collections::BinaryHeap;

use std::time::{Duration, Instant};

use crate::maze::{Cell, Grid};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Algo {
    AStar,
    DStar,
}

impl Algo {
    pub fn name(&self) -> &'static str {
        match self {
            Algo::AStar => "A*",
            Algo::DStar => "D* Lite",
        }
    }
}

pub struct SearchResult {
    pub path: Vec<u32>,
    pub nodes_visited: usize,
    pub elapsed: Duration,
}

fn manhattan(a: u32, b: u32, width: u32) -> u32 {
    let ax = a % width; let ay = a / width;
    let bx = b % width; let by = b / width;
    let dx = if ax > bx { ax - bx } else { bx - ax };
    let dy = if ay > by { ay - by } else { by - ay };
    dx + dy
}

fn neighbors(u: u32, grid: &Grid) -> Vec<u32> {
    let w = grid.width as u32;
    let cx = (u % w) as i32;
    let cy = (u / w) as i32;
    let mut out = Vec::with_capacity(4);
    for (dx, dy) in [(0i32, -1), (1, 0), (0, 1), (-1, 0)] {
        let nx = cx + dx;
        let ny = cy + dy;
        if nx < 0 || ny < 0 || nx as usize >= grid.width || ny as usize >= grid.height {
            continue;
        }
        let ni = (ny as u32) * w + nx as u32;
        if grid.cells[ni as usize] != Cell::Wall {
            out.push(ni);
        }
    }
    out
}

pub fn search(grid: &Grid, start: u32, goal: u32, algo: Algo) -> SearchResult {
    match algo {
        Algo::AStar => astar(grid, start, goal),
        Algo::DStar => dstar_lite(grid, start, goal),
    }
}

fn astar(grid: &Grid, start: u32, goal: u32) -> SearchResult {
    let t0 = Instant::now();
    let w = grid.width as u32;
    let size = grid.cells.len();

    let mut g_score = vec![u32::MAX; size];
    let mut came_from = vec![u32::MAX; size];
    let mut closed = vec![false; size];

    g_score[start as usize] = 0;
    let mut open: BinaryHeap<Reverse<(u32, u32)>> = BinaryHeap::new();
    open.push(Reverse((manhattan(start, goal, w), start)));

    let mut nodes_visited = 0usize;
    let mut found = false;

    while let Some(Reverse((_, current))) = open.pop() {
        if closed[current as usize] { continue; }
        closed[current as usize] = true;
        nodes_visited += 1;
        if current == goal { found = true; break; }

        let g_cur = g_score[current as usize];
        for n in neighbors(current, grid) {
            let tentative = g_cur + 1;
            if tentative < g_score[n as usize] {
                g_score[n as usize] = tentative;
                came_from[n as usize] = current;
                let f = tentative + manhattan(n, goal, w);
                open.push(Reverse((f, n)));
            }
        }
    }

    let mut path = Vec::new();
    if found {
        let mut cur = goal;
        loop {
            path.push(cur);
            if cur == start { break; }
            cur = came_from[cur as usize];
        }
        path.reverse();
    }

    SearchResult { path, nodes_visited, elapsed: t0.elapsed() }
}


fn dstar_lite(grid: &Grid, start: u32, goal: u32) -> SearchResult {
    let t0 = Instant::now();
    let w = grid.width as u32;
    let size = grid.cells.len();
    let mut g = vec![u32::MAX; size];
    let mut rhs = vec![u32::MAX; size];
    rhs[goal as usize] = 0;

    let key = |u: u32, g: &[u32], rhs: &[u32]| -> (u32, u32) {
        let m = g[u as usize].min(rhs[u as usize]);
        (m.saturating_add(manhattan(u, start, w)), m)
    };

    let recalc_rhs = |u: u32, g: &[u32], grid: &Grid| -> u32 {
        if u == goal { return 0; }
        let mut best = u32::MAX;
        for n in neighbors(u, grid) {
            best = best.min(g[n as usize].saturating_add(1));
        }
        best
    };

    let mut open: BinaryHeap<Reverse<((u32, u32), u32)>> = BinaryHeap::new();
    open.push(Reverse((key(goal, &g, &rhs), goal)));
    let mut nodes_visited = 0usize;

    loop {
        let k_top = match open.peek() {
            Some(&Reverse((k, _))) => k,
            None => break,
        };
        let k_start = key(start, &g, &rhs);
        if k_top >= k_start && g[start as usize] == rhs[start as usize] {
            break;
        }
        let Reverse((k_old, u)) = open.pop().unwrap();
        let k_new = key(u, &g, &rhs);
        if k_old < k_new {
            open.push(Reverse((k_new, u)));
            continue;
        }
        nodes_visited += 1;

        if g[u as usize] > rhs[u as usize] {
            g[u as usize] = rhs[u as usize];
        } else {
            g[u as usize] = u32::MAX;
            rhs[u as usize] = recalc_rhs(u, &g, grid);
            if g[u as usize] != rhs[u as usize] {
                open.push(Reverse((key(u, &g, &rhs), u)));
            }
        }
        for n in neighbors(u, grid) {
            rhs[n as usize] = recalc_rhs(n, &g, grid);
            if g[n as usize] != rhs[n as usize] {
                open.push(Reverse((key(n, &g, &rhs), n)));
            }
        }
    }

    let mut path = Vec::new();
    if g[start as usize] != u32::MAX {
        let mut cur = start;
        path.push(cur);
        while cur != goal && path.len() <= size {
            let mut best_g = u32::MAX;
            let mut best_n = u32::MAX;
            for n in neighbors(cur, grid) {
                if g[n as usize] < best_g {
                    best_g = g[n as usize];
                    best_n = n;
                }
            }
            if best_n == u32::MAX {
                path.clear();
                break;
            }
            cur = best_n;
            path.push(cur);
        }
        if cur != goal { path.clear(); }
    }

    SearchResult { path, nodes_visited, elapsed: t0.elapsed() }
}
