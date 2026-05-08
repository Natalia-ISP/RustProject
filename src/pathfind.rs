use std::cmp::Reverse;
use std::collections::BinaryHeap;
use std::time::{Duration, Instant};

use crate::maze::{Cell, Grid};

pub struct SearchResult {
    pub path: Vec<u32>,
    pub nodes_visited: usize,
    pub elapsed: Duration,
}

fn manhattan(a: u32, b: u32, width: u32) -> u32 {
    let ax = a % width;
    let ay = a / width;
    let bx = b % width;
    let by = b / width;
    let dx = if ax > bx { ax - bx } else { bx - ax };
    let dy = if ay > by { ay - by } else { by - ay };
    dx + dy
}

pub fn astar(grid: &Grid, start: u32, goal: u32) -> SearchResult {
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
        if closed[current as usize] {
            continue;
        }
        closed[current as usize] = true;
        nodes_visited += 1;

        if current == goal {
            found = true;
            break;
        }

        let cx = (current % w) as i32;
        let cy = (current / w) as i32;
        let g_cur = g_score[current as usize];

        for (dx, dy) in [(0i32, -1i32), (1, 0), (0, 1), (-1, 0)] {
            let nx = cx + dx;
            let ny = cy + dy;
            if nx < 0 || ny < 0 || nx as usize >= grid.width || ny as usize >= grid.height {
                continue;
            }
            let nidx = (ny as u32) * w + nx as u32;
            if grid.cells[nidx as usize] == Cell::Wall {
                continue;
            }
            let tentative = g_cur + 1;
            if tentative < g_score[nidx as usize] {
                g_score[nidx as usize] = tentative;
                came_from[nidx as usize] = current;
                let f = tentative + manhattan(nidx, goal, w);
                open.push(Reverse((f, nidx)));
            }
        }
    }

    let mut path = Vec::new();
    if found {
        let mut cur = goal;
        loop {
            path.push(cur);
            if cur == start {
                break;
            }
            cur = came_from[cur as usize];
        }
        path.reverse();
    }

    SearchResult {
        path,
        nodes_visited,
        elapsed: t0.elapsed(),
    }
}
