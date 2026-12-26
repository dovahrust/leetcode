const TARGET_LEN: usize = 12;

impl Solution {
    fn dfs(
        alice_shots: &[usize],
        bob_shots: &mut [usize],
        idx: usize,
        curr_score: usize,
        arrows_left: usize,
        res: &mut[usize], res_score: &mut usize
    ) {
        if idx == TARGET_LEN {
            if curr_score > *res_score {
                bob_shots[TARGET_LEN - 1] += arrows_left;

                for i in 0..TARGET_LEN {
                    res[i] = bob_shots[i];
                    *res_score = curr_score;
                }
            }

            return;
        }

        if arrows_left > alice_shots[idx] {
            bob_shots[idx] = alice_shots[idx] + 1;
            Self::dfs(alice_shots, bob_shots, idx + 1, curr_score + idx, arrows_left - alice_shots[idx] - 1, res, res_score);
            bob_shots[idx] = 0;
        }

        Self::dfs(alice_shots, bob_shots, idx + 1, curr_score, arrows_left, res, res_score);
    }

    pub fn maximum_bob_points(num_arrows: i32, alice_arrows: Vec<i32>) -> Vec<i32> {
        let mut alice_shots: [usize; TARGET_LEN] = [0; TARGET_LEN];
        for i in 0..TARGET_LEN { alice_shots[i] = alice_arrows[i] as usize; }

        let mut bob_shots: [usize; TARGET_LEN] = [0; TARGET_LEN];
        let mut res: [usize; TARGET_LEN] = [0; TARGET_LEN];
        let mut res_score: usize = 0;

        Self::dfs(&alice_shots, &mut bob_shots, 0, 0, num_arrows as usize, &mut res, &mut res_score);

        res.into_iter().map(|x| x as i32).collect::<Vec<_>>()
    }
}
