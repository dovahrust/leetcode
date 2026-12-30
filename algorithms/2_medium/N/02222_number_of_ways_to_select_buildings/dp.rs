impl Solution {
    pub fn number_of_ways(s: String) -> i64 {
        let mut t0: (i64, i64, i64) = (0, 0, 0);
        let mut t1: (i64, i64, i64) = (0, 0, 0);

        for &b in s.as_bytes() {
            match b {
                b'0' => {
                    t0.0 += 1;
                    t0.1 += t1.0;
                    t0.2 += t1.1;
                },
                b'1' => {
                    t1.0 += 1;
                    t1.1 += t0.0;
                    t1.2 += t0.1;
                },
                _ => unreachable!()
            }
        }

        t0.2 + t1.2
    }
}
