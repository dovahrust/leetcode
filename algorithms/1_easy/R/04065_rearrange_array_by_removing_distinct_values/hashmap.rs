use std::collections::HashMap;

impl Solution {
    pub fn rearrange_array(mut nums: Vec<i32>) -> Vec<i32> {
        let mut hashmap: HashMap<i32, usize> = HashMap::new();
        for &num in &nums {
            *hashmap.entry(num).or_insert(0) += 1;
        }

        nums.clear();
        loop {
            let i = nums.len();

            for (num, freq) in hashmap.iter_mut() {
                if *freq > 0 {
                    *freq -= 1;
                    nums.push(*num);
                }
            }

            if i == nums.len() { break; }

            nums[i..].sort_unstable();
        }

        nums
    }
}
