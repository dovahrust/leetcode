use std::collections::HashSet;

impl Solution {
    #[inline(always)]
    fn init_mask(bytes: &[u8]) -> u32 {
        let mut mask: u32 = 0;
        for &b in bytes {
            mask |= (1 << (b- b'a'));
        }
        mask
    }

    pub fn word_count(start_words: Vec<String>, target_words: Vec<String>) -> i32 {
        let mut hs: HashSet<u32> = HashSet::new();
        let mut res: i32 = 0;

        for w in start_words {
            let mask = Self::init_mask(w.as_bytes());
            hs.insert(mask);
        }

        for w in target_words {
            let mask = Self::init_mask(w.as_bytes());

            for &b in w.as_bytes() {
                let flag = (1_u32 << (b - b'a'));

                if hs.contains(&(flag ^ mask)) {
                    res += 1;
                    break;
                }
            }
        }

        res
    }
}
