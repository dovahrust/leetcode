impl Solution {
    pub fn three_fibonacci_sum(n: i32) -> bool {
        if (n & 1) != 0 { return false; }

        let mut a: i32 = 0;
        let mut b: i32 = 1;

        while (a + b) * 2 < n {
            (a, b) = (b, a + b);
        }

        (a + b) * 2 == n
    }
}
