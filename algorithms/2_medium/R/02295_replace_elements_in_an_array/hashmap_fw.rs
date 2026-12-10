use std::collections::HashMap;

impl Solution {
    pub fn array_change(mut nums: Vec<i32>, operations: Vec<Vec<i32>>) -> Vec<i32> {
        let len = nums.len();
        let mut hashmap: HashMap<i32, usize> = HashMap::with_capacity(2 * len);

        for (i, &num) in nums.iter().enumerate() {
            hashmap.insert(num, i);
        }

        for op in operations {
            let idx = hashmap.remove(&op[0]).unwrap();
            hashmap.insert(op[1], idx);
        }

        for (val, idx) in hashmap {
            nums[idx] = val;
        }

        nums
    }
}
