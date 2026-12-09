impl Solution {
    pub fn can_partition(nums: Vec<i32>) -> bool {
        assert!(nums.len() > 0 && nums.iter().all(|&n| n >= 0));

        let sum = if cfg!(debug_assertions) {
            nums.iter().try_fold(0_i32, |acc, &x| acc.checked_add(x)).expect("overflow")
        } else {
            nums.iter().map(|x| *x).sum::<i32>()
        };

        if (sum & 1) == 1 { return false; }

        let half = sum / 2;
        let max_num = *nums.iter().max().unwrap();

        // max_num > half can't fit in either side (all nums are positive).
        if max_num > half { return false; }

        // sum == 2*half, so if max_num == half the rest sums to half too
        if max_num == half { return true; }

        let mut dp = vec![false; half as usize + 1];
        dp[half as usize] = true;

        for num in nums {
            for i in 0..=((half - num) as usize) {
                dp[i] |= dp[i + num as usize];
            }

            if dp[0] { return true; }
        }

        false
    }
}
