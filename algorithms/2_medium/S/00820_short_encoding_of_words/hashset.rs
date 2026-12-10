use std::collections::HashSet;

impl Solution {
    pub fn minimum_length_encoding(words: Vec<String>) -> i32 {
        let words = words.into_iter().map(|w| {
            let mut b = w.into_bytes();
            b.reverse();
            b
        }).collect::<Vec<_>>();

        let mut set: HashSet<&[u8]> = HashSet::new();

        for w in &words {
            let w_len = w.len();

            if w_len <= 1 { continue; }

            for i in (0..(w_len - 1)).rev() {
                if !set.insert(&w[0..=i]) {
                    break;
                }
            }
        }

        let mut res: usize = 0;
        for w in &words {
            if set.insert(w) {
                res += w.len() + 1;
            }
        }

        res.try_into().unwrap()
    }
}
