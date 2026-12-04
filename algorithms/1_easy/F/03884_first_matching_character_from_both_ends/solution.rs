impl Solution {
    pub fn first_matching_index(s: String) -> i32 {
        if s.is_empty() { return -1; }

        let bytes = s.as_bytes();
        let mut lo = 0_usize;
        let mut hi = bytes.len() - 1;

        while lo <= hi {
            if bytes[lo] == bytes[hi] { return lo as i32; }

            lo += 1;
            hi -= 1;
        }

        -1
    }
}
