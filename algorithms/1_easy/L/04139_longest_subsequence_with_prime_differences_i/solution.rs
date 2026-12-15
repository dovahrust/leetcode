impl Solution {
    pub fn longest_good_subsequence(nums: Vec<i32>) -> i32 {
        ((nums.len() + 1) / 2).try_into().unwrap()
    }
}
