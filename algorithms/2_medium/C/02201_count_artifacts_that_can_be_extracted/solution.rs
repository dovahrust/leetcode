impl Solution {
    pub fn dig_artifacts(n: i32, artifacts: Vec<Vec<i32>>, dig: Vec<Vec<i32>>) -> i32 {
        assert!(n >= 1 && n <= 1000);
        let n = n as usize;
        let mut grid = vec![false; n * n];

        for d in dig {
            let (i, j) = (d[0] as usize, d[1] as usize);
            grid[i * n + j] = true;
        }

        let mut cnt: i32 = 0;

        // No two artifacts will overlap.
        // O(n^2) at worst case.
        'main_loop: for a in artifacts {
            let (i1, j1, i2, j2) = (a[0] as usize, a[1] as usize, a[2] as usize, a[3] as usize);

            for i in i1..=i2 {
                for j in j1..=j2 {
                    if !grid[i * n + j] {
                        continue 'main_loop;
                    }
                }
            }

            cnt += 1;
        }

        cnt
    }
}
