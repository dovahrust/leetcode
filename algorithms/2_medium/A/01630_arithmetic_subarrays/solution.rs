impl Solution {
    #[inline(always)]
    fn is_arithmetic(nums: &[i32], lo: usize, hi: usize, seen: &mut[bool]) -> bool {
        if lo == hi || lo + 1 == hi { return true; }

        let mut max = i32::MIN;
        let mut min = i32::MAX;

        for i in lo..=hi {
            max = max.max(nums[i]);
            min = min.min(nums[i]);
        }

        if max == min { return true; }

        let diff_val = (max - min) as usize;

        if diff_val % (hi - lo) != 0 { return false; }

        let diff_cons = diff_val / (hi - lo);

        for i in lo..=hi { seen[i - lo] = false; }

        for i in lo..=hi {
            let unmap_idx = ((nums[i] - min) as usize);

            if (unmap_idx % diff_cons) != 0 { return false; }

            let map_idx = unmap_idx / diff_cons;

            if seen[map_idx] { return false; }

            seen[map_idx] = true;
        }

        true
    }

    pub fn check_arithmetic_subarrays(nums: Vec<i32>, l: Vec<i32>, r: Vec<i32>) -> Vec<bool> {
        let n = nums.len();
        let m = l.len();
        let mut seen = vec![false; n];
        let mut res: Vec<bool> = Vec::with_capacity(m);

        for i in 0..m {
            res.push(Self::is_arithmetic(&nums, l[i] as usize, r[i] as usize, &mut seen));
        }

        res
    }
}
