use std::collections::HashMap;

impl Solution {
    pub fn kth_distinct(arr: Vec<String>, k: i32) -> String {
        let mut hm: HashMap<&String, usize> = HashMap::new();

        for a in &arr {
            *hm.entry(a).or_insert(0) += 1;
        }

        arr.iter()
            .filter(|a| hm[a] == 1)
            .nth((k - 1) as usize)
            .unwrap_or(&String::default())
            .clone()
    }
}
