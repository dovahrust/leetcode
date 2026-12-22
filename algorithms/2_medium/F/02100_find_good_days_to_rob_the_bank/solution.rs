impl Solution {
    pub fn good_days_to_rob_bank(security: Vec<i32>, time: i32) -> Vec<i32> {
        let len = security.len();
        let time = time as usize;

        if time == 0 { return (0..(len as i32)).collect(); }

        if len < 2 * time + 1 { return vec![]; }

        let mut is_valids = vec![true; len];
        is_valids[0] = false;
        is_valids[len - 1] = false;

        let mut pref: usize = 1;
        for i in 1..len {
            if security[i - 1] >= security[i] {
                pref += 1;
            } else {
                pref = 1;
            }

            is_valids[i] &= (pref > time);
        }

        let mut suff: usize = 1;
        for i in (0..(len - 1)).rev() {
            if security[i] <= security[i + 1] {
                suff += 1;
            } else {
                suff = 1;
            }

            is_valids[i] &= (suff > time);
        }

        is_valids
            .into_iter()
            .enumerate()
            .filter(|&(_, is_valid)| is_valid)
            .map(|(i, _)| i as i32)
            .collect::<Vec<i32>>()
    }
}
