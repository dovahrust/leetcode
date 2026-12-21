impl Solution {
    fn dfs(curr: i32, stones: &[i32], idx: usize, seen: &mut [bool], cols: usize) -> i32 {
        if idx == stones.len() { return curr.abs(); }

        if seen[idx * cols + (curr.abs() as usize)] { return i32::MAX; }

        seen[idx * cols + (curr.abs() as usize)] = true;

        Self::dfs(curr + stones[idx], stones, idx + 1, seen, cols)
        .min(Self::dfs(curr - stones[idx], stones, idx + 1, seen, cols))
    }

    pub fn last_stone_weight_ii(stones: Vec<i32>) -> i32 {
        let sum: i32 = stones.iter().sum();

        let rows = stones.len();
        let cols = (sum + 1) as usize;
        let mut seen = vec![false; rows * cols];

        Self::dfs(0, &stones, 0, &mut seen, cols)
    }
}
