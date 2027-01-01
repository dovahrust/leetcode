impl Solution {
    fn dfs(res: &mut[i32], mut idx: usize, n: usize, seen: &mut[bool]) -> bool {
        let res_len = res.len();

        while idx < res_len && res[idx] != -1 { idx += 1; }

        if idx == res_len { return true; }
    
        for i in (1..=n).rev() {
            if seen[i] { continue; }

            if i != 1 && idx + i >= res_len { return false; }

            if i != 1 && res[idx + i] != -1 { continue; }
        
            res[idx] = i as i32;

            if i != 1 { res[idx + i] = i as i32 }
    
            seen[i] = true;

            if Self::dfs(res, idx + 1, n, seen) {
                return true;
            }

            seen[i] = false;

            res[idx] = -1;

            if i != 1 { res[idx + i] = -1 }
        }

        false
    }

    pub fn construct_distanced_sequence(n: i32) -> Vec<i32> {
        let n = n as usize;
        let mut res = vec![-1_i32; (2 * n) - 1];
        let mut seen = vec![false; n + 1];

        match Self::dfs(&mut res, 0, n, &mut seen) {
            true => res,
            false => unreachable!(),
        }
    }
}
