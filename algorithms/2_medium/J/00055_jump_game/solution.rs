impl Solution {
    pub fn can_jump(nums: Vec<i32>) -> bool {
        debug_assert!(!nums.is_empty());
        let len = nums.len();
        let mut max: usize = 0;

        for i in 0..(len - 1) {
            max = max.max((nums[i] as usize) + i);

            if max <= i { return false; }
        }

        true
    }
}
