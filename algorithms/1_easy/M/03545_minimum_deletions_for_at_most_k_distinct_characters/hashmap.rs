use std::collections::HashMap;
use std::cmp::Reverse;

impl Solution {
    pub fn min_deletion(s: String, k: i32) -> i32 {
        let mut freq: Vec<usize> = s.chars().fold(HashMap::new(), |mut hm, ch| {
            *hm.entry(ch).or_insert(0) += 1;
            hm
        })
        .values()
        .cloned()
        .collect();

        freq.sort_unstable_by_key(|&v| Reverse(v));

        freq.into_iter().skip(k as usize).sum::<usize>().try_into().unwrap()
    }
}
