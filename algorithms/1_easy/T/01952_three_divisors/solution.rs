impl Solution {
    #[inline(always)]
    fn is_prime(v: i32) -> bool {
        if v <= 1 { return false; }

        let sqrt = v.isqrt();

        for i in 2..=sqrt {
            if v % i == 0 { return false; }
        }

        true
    }

    pub fn is_three(n: i32) -> bool {
        if n <= 1 { return false; }

        let sqrt = n.isqrt();

        if sqrt * sqrt != n { return false; }

        Self::is_prime(sqrt)
    }
}
