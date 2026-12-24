use std::collections::HashMap;

#[derive(Eq, PartialEq, Clone, Copy)]
enum State {
    Once,
    Multi,
}

impl Solution {
    pub fn find_lonely(nums: Vec<i32>) -> Vec<i32> {
        let mut res: Vec<i32> = Vec::new();
        let mut hm: HashMap<i32, State> = HashMap::new();
        for &num in &nums {
            hm.entry(num).and_modify(|state| *state = State::Multi).or_insert(State::Once);
        }

        for num in nums {
            if 
                hm.get(&num) == Some(&State::Once) &&
                !hm.contains_key(&(num - 1)) &&
                !hm.contains_key(&(num + 1))
            {
                res.push(num);
            }
        }

        res
    }
}
