impl Solution {
    pub fn is_covered(ranges: Vec<Vec<i32>>, l: i32, r: i32) -> bool {
        const MAX: i32 = 50;
        const MIN: i32 = 1;

        let mut arr = [0_i32; (MAX + 2) as usize];

        assert!(l >= MIN && l <= r && r <= MAX);

        for range in ranges {
            let (lo, hi) = (range[0], range[1]);

            assert!(lo >= MIN && lo <= hi && hi <= MAX);

            arr[lo as usize] += 1;
            arr[(hi + 1) as usize] -= 1;
        }

        for i in MIN..=MAX {
            arr[i as usize] += arr[(i - 1) as usize];
        }

        for i in l..=r {
            if arr[i as usize] == 0 {
                return false;
            }
        }

        true
    }
}
