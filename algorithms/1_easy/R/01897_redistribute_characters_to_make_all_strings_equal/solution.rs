impl Solution {
    pub fn make_equal(words: Vec<String>) -> bool {
        let words_len = words.len();
        let total_bytes = words.iter().map(|x| x.len()).sum::<usize>();

        if total_bytes % words_len != 0 { return false; }

        let mut freqs: [usize; 256] = [0; 256];

        for w in words {
            for &b in w.as_bytes() {
                freqs[b as usize] += 1;
            }
        }

        freqs.into_iter().all(|f| f == 0 || f % words_len == 0)
    }
}
