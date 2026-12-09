impl Solution {
    pub fn minimum_average_difference(nums: Vec<i32>) -> i32 {
        if nums.is_empty() { return -1; }

        let len = nums.len();
        let mut r_sum: i64 = nums.iter().map(|&x| x as i64).sum();
        let mut l_sum: i64 = 0;
        let mut min_abs_diff = i64::MAX;
        let mut min_abs_diff_pos = usize::MAX;
        for (i, num) in nums.into_iter().enumerate() {
            l_sum += num as i64;
            r_sum -= num as i64;

            let l_mean = l_sum / ((i + 1) as i64);
            let r_mean = if i == len - 1 { 0 } else { r_sum / ((len - 1 - i) as i64)};

            let abs_diff = (l_mean - r_mean).abs();

            if abs_diff < min_abs_diff {
                min_abs_diff = abs_diff;
                min_abs_diff_pos = i; 
            }
        }

        min_abs_diff_pos.try_into().unwrap()
    }
}
