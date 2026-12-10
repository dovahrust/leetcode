impl Solution {
    pub fn largest_sum_of_averages(nums: Vec<i32>, k: i32) -> f64 {
        let len = nums.len();
        let k = k as usize;
        let mut dp = vec![vec![f64::NEG_INFINITY; k + 1]; len + 1];

        dp[len][0] = 0.0;

        for i in (0..len).rev() {
            let mut sum: f64 = 0.0;
            for j in i..len {
                sum += nums[j] as f64;
                let w = (j - i + 1) as f64;
                let avg = sum / w;

                for z in 1..=k {
                    dp[i][z] = dp[i][z].max(avg + dp[j + 1][z - 1])
                }
            }
        }

        dp[0][1..=k].iter().copied().reduce(f64::max).unwrap()
    }
}
