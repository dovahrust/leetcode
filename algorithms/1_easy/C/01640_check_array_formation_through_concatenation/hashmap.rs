use std::collections::HashMap;

impl Solution {
    pub fn can_form_array(arr: Vec<i32>, pieces: Vec<Vec<i32>>) -> bool {
        let mut hm: HashMap<i32, Vec<i32>> = HashMap::with_capacity(2 * pieces.len());
        for p in pieces {
            hm.insert(p[0], p);
        }

        let a_len = arr.len();
        let mut i: usize = 0;

        while i < a_len {
            let Some(p) = hm.get(&arr[i]) else { return false; };

            let p_len = p.len();

            if p != &arr[i..(i + p_len)] { return false; }

            i += p_len;
        }

        true
    }
}
