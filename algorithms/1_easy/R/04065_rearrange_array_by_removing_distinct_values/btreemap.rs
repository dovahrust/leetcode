use std::collections::BTreeMap;

impl Solution {
    pub fn rearrange_array(mut nums: Vec<i32>) -> Vec<i32> {
        let mut map: BTreeMap<i32, usize> = BTreeMap::new();
        for &num in &nums {
            *map.entry(num).or_insert(0) += 1;
        }

        nums.clear();
        loop {
            let i = nums.len();

            for (num, freq) in map.iter_mut() {
                if *freq > 0 {
                    *freq -= 1;
                    nums.push(*num);
                }
            }

            if i == nums.len() { break; }
        }

        nums
    }
}
