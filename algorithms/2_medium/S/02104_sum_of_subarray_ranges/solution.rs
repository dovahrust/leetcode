impl Solution {
    pub fn sub_array_ranges(nums: Vec<i32>) -> i64 {
        let len = nums.len();
        let mut res: i64 = 0;

        for i in 0..len {
            let mut max: i64 = nums[i] as i64;
            let mut min: i64 = nums[i] as i64;

            for j in i..len {
                max = max.max(nums[j] as i64);
                min = min.min(nums[j] as i64);

                res += (max - min);
            }
        }

        res
    }
}
