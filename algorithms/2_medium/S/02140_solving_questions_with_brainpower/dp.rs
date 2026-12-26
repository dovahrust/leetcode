impl Solution {
    pub fn most_points(questions: Vec<Vec<i32>>) -> i64 {
        let len = questions.len();
        let mut dp: Vec<i64> = vec![0; len + 1];

        for (i, q) in questions.into_iter().enumerate().rev() {
            let (point, brain_power) = (q[0] as i64, q[1] as usize);
            let skip = dp[i + 1];
            let keep = point + if i + brain_power + 1 < len { dp[i + brain_power + 1] } else { 0 };
            dp[i] = skip.max(keep);
        }

        dp[0]
    }
}
