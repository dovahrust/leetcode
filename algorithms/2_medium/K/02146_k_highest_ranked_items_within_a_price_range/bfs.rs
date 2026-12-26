use std::collections::VecDeque;

impl Solution {
    pub fn highest_ranked_k_items(grid: Vec<Vec<i32>>, pricing: Vec<i32>, start: Vec<i32>, k: i32) -> Vec<Vec<i32>> {
        let (min, max) = (pricing[0], pricing[1]);
        let (si, sj) = (start[0] as isize, start[1] as isize);
        let k = k as usize;
        let (rows, cols) = (grid.len() as isize, grid[0].len() as isize);
        let mut seen = vec![false; (rows * cols) as usize];
        let mut q: VecDeque<(isize, isize)> = VecDeque::new();
        let mut items: Vec<(i32, i32, isize, isize)> = Vec::with_capacity(k + (2 * rows.max(cols)) as usize);
        let mut rank: i32 = 0;

        q.push_back((si, sj));
        seen[(si * cols + sj) as usize] = true;

        while !q.is_empty() {
            if items.len() >= k { break; }

            let q_len = q.len();
            for _ in 0..q_len {
                let (i, j) = q.pop_front().unwrap();

                if let val = grid[i as usize][j as usize] && val >= min && val <= max {
                    items.push((rank, val, i, j));
                }

                for (dx, dy) in [(-1, 0), (1, 0), (0, -1), (0, 1)] {
                    let (ni, nj) = (i + dx, j + dy);

                    if ni < 0 || ni >= rows || nj < 0 || nj >= cols {
                        continue;
                    }

                    const WALL: i32 = 0;

                    if grid[ni as usize][nj as usize] == WALL || seen[(ni * cols + nj) as usize]  { continue; }

                    q.push_back((ni, nj));
                    seen[(ni * cols + nj) as usize] = true;
                }
            }

            rank += 1;
        }

        items.sort_unstable();

        items.into_iter().map(|(_, _, i, j)| vec![i as i32, j as i32]).take(k).collect::<Vec<_>>()
    }
}
