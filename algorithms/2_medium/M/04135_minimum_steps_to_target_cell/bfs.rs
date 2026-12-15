use std::collections::VecDeque;

const U: i32 = 1;
const R: i32 = 2;
const D: i32 = 4;
const L: i32 = 8;

impl Solution {
    pub fn min_steps_to_target(grid: Vec<Vec<i32>>, target: Vec<i32>) -> i32 {
        let rows = grid.len();
        let cols = grid[0].len();
        let mut q: VecDeque<(usize, usize)> = VecDeque::with_capacity(2 * (rows + cols));
        let mut seen = vec![false; rows * cols];
        let (ti, tj) = (target[0] as usize, target[1] as usize);

        for j in 0..cols {
            if !seen[0 * cols + j] && (grid[0][j] & U) != 0 {
                q.push_back((0, j));
                seen[0 * cols + j] = true;
            }

            if !seen[(rows - 1) * cols + j] && (grid[rows - 1][j] & D) != 0 {
                q.push_back((rows - 1, j));
                seen[(rows - 1) * cols + j] = true;
            }
        }

        for i in 0..rows {
            if !seen[i * cols] && (grid[i][0] & L) != 0 {
                q.push_back((i, 0));
                seen[i * cols] = true;
            }

            if !seen[i * cols + cols - 1] && (grid[i][cols - 1] & R) != 0 {
                q.push_back((i, cols - 1));
                seen[i * cols + cols - 1] = true;
            }
        }

        let mut steps: usize = 0;

        while !q.is_empty() {
            let q_len = q.len();
            steps += 1;

            for _ in 0..q_len {
                let (i, j) = q.pop_front().unwrap();

                if i == ti && j == tj { return steps.try_into().unwrap(); }

                if j > 0 &&  (grid[i][j] & L) != 0  && !seen[i * cols + j - 1] {
                    seen[i * cols + j - 1] = true;
                    q.push_back((i, j - 1));
                }

                if j + 1 < cols &&  (grid[i][j] & R) != 0  && !seen[i * cols + j + 1] {
                    seen[i * cols + j + 1] = true;
                    q.push_back((i, j + 1));
                }

                if i > 0 &&  (grid[i][j] & U) != 0  && !seen[(i - 1) * cols + j] {
                    seen[(i - 1) * cols + j] = true;
                    q.push_back((i - 1, j));
                }

                if i + 1 < rows &&  (grid[i][j] & D) != 0  && !seen[(i + 1) * cols + j] {
                    seen[(i + 1) * cols + j] = true;
                    q.push_back((i + 1, j));
                }
            }
        }

        -1
    }
}
