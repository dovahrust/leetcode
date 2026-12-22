impl Solution {
    pub fn min_deletion(s: String, k: i32) -> i32 {
        if k >= 256 { return 0; }

        if k <= 0 { return s.len().try_into().unwrap(); }

        let mut freqs: [usize; 256] = [0; 256];

        s.as_bytes().iter().for_each(|&b| freqs[b as usize] += 1);

        freqs.sort_unstable_by(|a, b| b.cmp(&a));

        freqs[(k as usize)..].iter().sum::<usize>().try_into().unwrap()
    }
}
