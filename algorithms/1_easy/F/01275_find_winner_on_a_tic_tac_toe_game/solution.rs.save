impl Solution {
    #[inline(always)]
    fn is_win(state: u32) -> bool {
        const COND1: u32 = 0b_100_010_001;
        const COND2: u32 = 0b_001_010_100;
        const COND3: u32 = 0b_000_000_111;
        const COND4: u32 = 0b_001_001_001;

        if (COND1 & state) == COND1 || (COND2 & state) == COND2 {
            return true;
        }

        for i in 0..3 {
            let shift3 = i * 3;
            if ((COND3 << shift3) & state) == (COND3 << shift3) ||((COND4 << i) & state) == (COND4 << i) {
                return true;
            }
        }

        false
    }

    pub fn tictactoe(moves: Vec<Vec<i32>>) -> String {
        let mut a: u32 = 0;
        let mut b: u32 = 0;

        for (idx, m) in moves.iter().enumerate() {
            let (i, j) = (m[0] as u32, m[1] as u32);
            let flag = 1 << ((3 - i - 1) * 3 + j);

            if (idx & 1) == 0 {
                a |= flag;

                if Self::is_win(a) { return "A".to_string(); }
            } else {
                b|= flag;

                if Self::is_win(b) { return "B".to_string(); }
            }
        }

        match moves.len() {
            9 => "Draw".to_string(),
            _ => "Pending".to_string(),
        }
    }
}
