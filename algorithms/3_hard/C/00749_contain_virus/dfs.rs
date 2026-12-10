#[derive(Copy, Clone, Eq, PartialEq)]
enum State {
    Ok,
    OkInProgress,
    Infected,
    InfectedInProgress,
    InfectedBlocked,
}

struct WallsCells(usize, usize);

impl Solution {

    #[inline(always)]
    fn reset_ok_progress_to_ok(is_infected: &mut[State], rows: usize, cols: usize) {
        for i in 0..rows {
            for j in 0..cols {
                 if is_infected[i * cols + j] == State::OkInProgress {
                    is_infected[i * cols + j] = State::Ok;
                }
            }
        }
    }

    fn dfs_cnt_walls(is_infected: &mut[State], rows: isize, cols: isize, i: isize, j: isize) -> WallsCells {
        if i < 0 || i >= rows || j < 0 || j >= cols { return WallsCells(0, 0); }

        match is_infected[(i * cols + j) as usize] {
            State::Ok => {
                is_infected[(i * cols + j) as usize] = State::OkInProgress;
                WallsCells(1, 1)
            },
            State::OkInProgress => {
                WallsCells(1, 0)
            },
            State::Infected => {
                is_infected[(i * cols + j) as usize] = State::InfectedInProgress;

                let mut walls: usize = 0;
                let mut cells: usize = 0;

                for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                    let WallsCells(w, c) = Self::dfs_cnt_walls(is_infected, rows, cols, i + dx, j + dy);
                    walls += w;
                    cells += c;
                }
                
                WallsCells(walls, cells)
            },
            _ => WallsCells(0, 0),
        }
    }

    fn dfs_block_region(is_infected: &mut[State], rows: isize, cols: isize, i: isize, j: isize) {
        if i < 0 || i >= rows || j < 0 || j >= cols { return; }

        match is_infected[(i * cols + j) as usize] {
            State::InfectedInProgress => {
                is_infected[(i * cols + j) as usize] = State::InfectedBlocked;

                Self::dfs_block_region(is_infected, rows, cols, i + 1, j);
                Self::dfs_block_region(is_infected, rows, cols, i - 1, j);
                Self::dfs_block_region(is_infected, rows, cols, i, j + 1);
                Self::dfs_block_region(is_infected, rows, cols, i, j - 1);
            },
            _ => {},
        };
    }

    fn dfs_expand_region(is_infected: &mut[State], rows: isize, cols: isize, i: isize, j: isize) {
        if i < 0 || i >= rows || j < 0 || j >= cols { return; }

        match is_infected[(i * cols + j) as usize] {
            State::Ok => {
                is_infected[(i * cols + j) as usize] = State::Infected;
            },
            State::InfectedInProgress => {
                is_infected[(i * cols + j) as usize] = State::Infected;

                Self::dfs_expand_region(is_infected, rows, cols, i + 1, j);
                Self::dfs_expand_region(is_infected, rows, cols, i - 1, j);
                Self::dfs_expand_region(is_infected, rows, cols, i, j + 1);
                Self::dfs_expand_region(is_infected, rows, cols, i, j - 1);
            },
            _ => {},
        };
    }

    pub fn contain_virus(is_infected_tmp: Vec<Vec<i32>>) -> i32 {
        let (rows, cols) = (is_infected_tmp.len(), is_infected_tmp[0].len());

        let mut is_infected: Vec<State> = vec![State::Ok; rows * cols];

        for i in 0..rows {
            for j in 0..cols {
                if is_infected_tmp[i][j] == 1 {
                    is_infected[i * cols + j] = State::Infected;
                }     
            }
        }

        let mut used_walls: usize = 0;
        loop {
            let mut walls_need: usize = 0;
            let mut cells_cnt: usize = 0;
            let mut region_i: usize = usize::MAX;
            let mut region_j: usize = usize::MAX;

            for i in 0..rows {
                for j in 0..cols {
                    if is_infected[i * cols + j] == State::Infected {
                        let WallsCells(w , c) = Self::dfs_cnt_walls(&mut is_infected, rows as isize, cols as isize, i as isize, j as isize);

                        if c > cells_cnt {
                            cells_cnt = c;
                            walls_need = w;
                            region_i = i;
                            region_j = j;
                        }

                        Self::reset_ok_progress_to_ok(&mut is_infected, rows, cols);
                    }
                }
            }

            if walls_need == 0 { return used_walls.try_into().unwrap(); }

            used_walls += walls_need;

            Self::dfs_block_region(&mut is_infected, rows as isize, cols as isize, region_i as isize, region_j as isize);

            for i in 0..rows {
                for j in 0..cols {
                    if is_infected[i * cols + j] == State::InfectedInProgress {
                        Self::dfs_expand_region(&mut is_infected, rows as isize, cols as isize, i as isize, j as isize);
                    }
                }
            }
        }
    }
}
