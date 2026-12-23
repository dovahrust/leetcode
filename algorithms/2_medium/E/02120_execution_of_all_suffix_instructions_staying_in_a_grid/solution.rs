impl Solution {
    #[inline(always)]
    fn calc(n: i32, mut i: i32, mut j: i32, instructions: &[u8]) -> i32 {
        let mut cnt: i32 = 0;

        for &b in instructions {
            match b {
                b'R' => j += 1,
                b'L' => j -= 1,
                b'U' => i -= 1,
                b'D' => i += 1,
                _ => unreachable!(),
            }

            if i >= n || j >= n || i < 0 || j < 0 {
                return cnt;
            }

            cnt += 1;
        }

        cnt
    }

    pub fn execute_instructions(n: i32, start_pos: Vec<i32>, s: String) -> Vec<i32> {
        let bytes = s.as_bytes();
        let len = bytes.len();
        let (si, sj) = (start_pos[0], start_pos[1]);
        let mut res: Vec<i32> = Vec::with_capacity(len);

        for i in 0..len {
            res.push(Self::calc(n, si, sj, &bytes[i..]));
        }

        res
    }
}
