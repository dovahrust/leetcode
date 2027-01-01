impl Solution {
    pub fn get_sum_absolute_differences(mut nums: Vec<i32>) -> Vec<i32> {
        let n = nums.len();
        let mut sum_r: i64 = nums.iter().map(|x| *x as i64).sum::<i64>();
        let mut sum_l: i64 = 0;

        for i in 0..n {
            let num = nums[i] as i64;
            sum_r -= num;
            let w_r = (n - (i + 1)) as i64;
            let w_l = i as i64;

            let min_sum_r = w_r * num;
            let max_sum_l = w_l * num;

            let diff = (sum_r - min_sum_r) + (max_sum_l - sum_l);
            nums[i] = diff as i32;

            sum_l += num;
        }

        nums
    }
}
