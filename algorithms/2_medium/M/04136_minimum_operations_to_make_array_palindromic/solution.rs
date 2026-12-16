use std::collections::HashMap;

impl Solution {
    fn find_parents(parents: &mut HashMap<i32, i32>, mut v: i32) -> i32 {
        let mut p = match parents.get(&v) {
            Some(&p) => p,
            None => {
                parents.insert(v, v);
                v
            }
        };

        while p != v {
            let pp = parents[&p];
            parents.insert(v, pp);
            v = pp;
            p = parents[&v];
        }

        v
    }

    pub fn min_operations(nums: Vec<i32>) -> i32 {
        let len = nums.len();

        if len <= 1 { return 0; }

        let mut lo: usize = 0;
        let mut hi: usize = len - 1;
        let mut cnt: usize = 0;
        let mut parents: HashMap<i32, i32> = HashMap::new();

        while lo < hi {
            let p1 = Self::find_parents(&mut parents, nums[lo]);
            let p2 = Self::find_parents(&mut parents, nums[hi]);

            lo += 1;
            hi -= 1;

            if p1 == p2 { continue; }

            *parents.get_mut(&p1).unwrap() = p2;
            cnt += 1;
        }

        cnt.try_into().unwrap()
    }
}
