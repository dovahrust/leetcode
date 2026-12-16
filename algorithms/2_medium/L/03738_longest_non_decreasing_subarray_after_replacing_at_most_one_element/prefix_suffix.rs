impl Solution {
    pub fn longest_subarray(nums: Vec<i32>) -> i32 {
        let len = nums.len();

        if len <= 2 { return len as i32; }

        let mut j: usize = 0;
        let mut pref: i32 = 0;
        let mut res: i32 = 0;
        for i in 0..len {
            // j = endpoint of the longest non-decreasing run starting at i+1
            // (clamped to [i+1, len-1]). Monotone across iterations: we only
            // ever extend j, never rescan, so total while-loop work is O(n).
            j = j.max(i + 1).min(len - 1);

            while j + 1 < len && nums[j] <= nums[j + 1] {
                j += 1;
            }
    
            let suff = (j - i) as i32;

            res = res.max(pref + 1).max(1 + suff);
    
            if i > 0 && i + 1 < len && nums[i - 1] <= nums[i + 1] {
                res = res.max(pref + 1 + suff);
            }

            if i > 0 && nums[i - 1] <= nums[i] {
                pref += 1;
            } else {
                pref = 1;
            }
        }

        res
    }
}
