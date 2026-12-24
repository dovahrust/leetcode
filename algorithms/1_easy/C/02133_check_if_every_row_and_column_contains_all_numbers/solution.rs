impl Solution {
    pub fn check_valid(matrix: Vec<Vec<i32>>) -> bool {
        let n = matrix.len();
        let mut seen = vec![false; n + 1];

        for j in 0..n {
            seen.iter_mut().for_each(|x| *x = false);

            for i in 0..n {
                let v = matrix[i][j];

                if v <= 0 || (v as usize) > n { return false; }

                let v = v as usize;

                if seen[v] { return false; }

                seen[v] = true;
            }
        }

        for (i, m) in matrix.into_iter().enumerate() {
            seen.iter_mut().for_each(|x| *x = false);

            for v in m {
                if v <= 0 || (v as usize) > n { return false; }

                let v = v as usize;

                if seen[v] { return false; }

                seen[v] = true;
            }
        }

        true
    }
}
