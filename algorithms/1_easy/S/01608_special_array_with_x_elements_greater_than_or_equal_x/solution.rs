impl Solution {
    pub fn special_array(mut nums: Vec<i32>) -> i32 {
        nums.sort_unstable();

        let n = nums.len();

        if (n as i32) <= nums[0] { return n as i32; }

        for i in 1..n {
            let v = (n - i) as i32;

            if v <= nums[i] && v > nums[i - 1] { return v; }
        }

        -1
    }
}
