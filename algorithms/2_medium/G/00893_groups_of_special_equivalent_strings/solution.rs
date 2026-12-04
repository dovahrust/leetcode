use std::collections::HashSet;

impl Solution {
    pub fn num_special_equiv_groups(words: Vec<String>) -> i32 {
        let mut set: HashSet<[u8; 52]> = HashSet::with_capacity(words.len() * 4);

        for w in words {
            debug_assert!(w.len() <= 20);

            let mut freqs = [0_u8; 52];
            for (i, &byte) in w.as_bytes().iter().enumerate() {
                debug_assert!(byte >= b'a' && byte <= b'z');
                let freqs_idx = ((byte - b'a') as usize) + if (i & 1) == 1 { 0 } else { 26 };

                freqs[freqs_idx] += 1;
            }

            set.insert(freqs);
        }

        set.len() as i32
    }
}
