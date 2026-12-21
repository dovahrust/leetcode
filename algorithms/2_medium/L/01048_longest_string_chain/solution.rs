impl Solution {
    fn is_wa_predecessor_of_wb(wa: &[u8], wb: &[u8]) -> bool {
        let wa_len = wa.len();
        let wb_len = wb.len();

        if wb_len != wa_len + 1 { return false; }

        let mut skip_used = false;
        let mut i: usize = 0;
        let mut j: usize = 0;

        while i < wa_len && j < wb_len {
            if wa[i] != wb[j] {
                if skip_used { return false; }

                skip_used = true;
                j += 1;
            } else {
                i += 1;
                j += 1;
            }
        }

        true
    }

    pub fn longest_str_chain(mut words: Vec<String>) -> i32 {
        words.sort_unstable_by_key(|w| w.len());

        let len = words.len();
        let mut longest: Vec<usize> = vec![1; len];

        for i in 0..len {
            for j in (i + 1)..len {
                if Self::is_wa_predecessor_of_wb(words[i].as_bytes(), words[j].as_bytes()) {
                    longest[j] = longest[j].max(longest[i] + 1);
                }
            }
        }

        longest.into_iter().max().unwrap().try_into().unwrap()
    }
}
