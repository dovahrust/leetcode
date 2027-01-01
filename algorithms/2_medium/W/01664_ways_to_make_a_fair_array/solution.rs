impl Solution {
    pub fn ways_to_make_fair(nums: Vec<i32>) -> i32 {
        let len = nums.len();
        let total_sum_odd: i64 = (1..len).step_by(2).into_iter().map(|x| nums[x] as i64).sum::<i64>();
        let total_sum_even: i64 = (0..len).step_by(2).into_iter().map(|x| nums[x] as i64).sum::<i64>();
        let mut curr_sum_odd: i64 = 0;
        let mut curr_sum_even: i64 = 0;
        let mut  cnt: usize = 0;

        for i in 0..len {
            let l_odd = curr_sum_odd;
            let l_eve = curr_sum_even;

            let r_odd = total_sum_odd - l_odd - if (i & 1) == 1 { nums[i] as i64 } else { 0 };
            let r_eve = total_sum_even - l_eve - if (i & 1) == 0 { nums[i] as i64 } else { 0 };

            if r_eve + l_odd == r_odd + l_eve {
                cnt += 1;
            }

            if (i & 1) == 1 {
                curr_sum_odd += nums[i] as i64;
            } else {
                curr_sum_even += nums[i] as i64;
            }
        }

        cnt.try_into().unwrap()
    }
}
