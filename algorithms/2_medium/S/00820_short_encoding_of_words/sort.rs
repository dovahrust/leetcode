impl Solution {
    pub fn minimum_length_encoding(mut words: Vec<String>) -> i32 {
        words.sort_unstable_by_key(|w| std::cmp::Reverse(w.len()));

        let len = words.len();
        let mut res: usize = 0;

        for i in 0..len {
            if words[0..i].iter().any(|w| w.ends_with(&words[i])) {
                continue;
            }

            res += words[i].len() + 1;
        }

        res.try_into().unwrap()
    }
}
