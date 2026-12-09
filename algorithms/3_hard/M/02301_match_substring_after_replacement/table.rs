impl Solution {

    #[inline(always)]
    fn is_eq(b1: &[u8], b2: &[u8], table: &[[bool; 256]]) -> bool {
        let len = b1.len();

        for i in 0..len {
            if b1[i] != b2[i] && !table[b2[i] as usize][b1[i] as usize] {
                return false;
            }
        }

        true
    }

    pub fn match_replacement(s: String, sub: String, mappings: Vec<Vec<char>>) -> bool {
        if s.len() < sub.len() { return false; }

        let mut table = vec![[false; 256]; 256];

        for m in mappings {
            let (u, v) = (m[0] as u8, m[1] as u8);

            table[u as usize][v as usize] = true;
        }

        let sub_bytes = sub.as_bytes();
        let sub_len = sub_bytes.len();
        let s_bytes = s.as_bytes();
        let s_len = s_bytes.len();

        for i in 0..=(s_len - sub_len) {
            if Self::is_eq(&s_bytes[i..(i + sub_len)], sub_bytes, &table) {
                return true;
            }
        }

        false
    }
}
