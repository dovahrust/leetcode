impl Solution {
    pub fn find_farmland(land: Vec<Vec<i32>>) -> Vec<Vec<i32>> {
        let rows = land.len();
        let cols = land[0].len();
        let mut parents: Vec<(i32, i32)> = vec![(-1, -1); rows * cols];
        let mut res: Vec<Vec<i32>> = Vec::new();

        for i in 0..rows {
            for j in 0..cols {
                if land[i][j] == 1 {
                    if i > 0 && land[i - 1][j] == 1 {
                        parents[i * cols + j] = parents[(i - 1) * cols + j];
                    } else if j > 0 && land[i][j - 1] == 1 {
                        parents[i * cols + j] = parents[i * cols + j - 1];
                    } else {
                        parents[i * cols + j] = (i as i32, j as i32);
                    }

                    if (i +  1 == rows || land[i + 1][j] == 0) &&
                       (j +  1 == cols || land[i][j + 1] == 0) {
                        let (pi, pj) = parents[i * cols + j];
                        res.push(vec![pi, pj, i as i32, j as i32]);
                    }
                }
            }
        }

        res
    }
}
