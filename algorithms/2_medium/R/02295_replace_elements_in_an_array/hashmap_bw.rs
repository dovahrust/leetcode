use std::collections::HashMap;

impl Solution {
    pub fn array_change(mut nums: Vec<i32>, operations: Vec<Vec<i32>>) -> Vec<i32> {
        let mut hashmap = HashMap::with_capacity(2 * operations.len());

        for op in operations.into_iter().rev() {
            let (u, v) = (op[0], op[1]);

            if let Some(z) = hashmap.remove(&v) {
                hashmap.insert(u, z);
            } else {
                hashmap.insert(u, v);
            }
        }

        for u in nums.iter_mut() {
            if let Some(&v) = hashmap.get(u) {
                *u = v;
            }
        }

        nums
    }
}
