impl Solution {
    pub fn divide(dividend: i32, divisor: i32) -> i32 {
        let is_neg = (dividend < 0) != (divisor < 0);
        let (mut dd, mut dv) = ((dividend as i64).abs(), (divisor as i64).abs());

        if dv > dd { return 0; }

        let mut base: i64 = 1;

        while (dv << 1) <= dd {
            dv <<= 1;
            base <<= 1;
        }

        let mut res: i64 = 0;
        while dd >= dv && dv != 0 {
            res += base;
            dd -= dv;
            while dv > dd && dv != 0 {
                dv >>= 1;
                base >>= 1;
            }
        }

        if is_neg { res = -res; }

        if res < (i32::MIN as i64) { return i32::MIN; }

        if res > (i32::MAX as i64) { return i32::MAX; }

        res as i32
    }
}
