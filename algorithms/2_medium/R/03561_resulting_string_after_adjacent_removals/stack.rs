impl Solution {
    #[inline]
    fn are_consecutive(a: u8, b: u8) -> bool {
        a == b - 1 || 
        a == b + 1 || 
        (a == b'z' && b == b'a') ||
        (a == b'a' && b == b'z')
    }

    pub fn resulting_string(s: String) -> String {
        let mut stack_len: usize = 0;
        let mut bytes = s.into_bytes();
        let len = bytes.len();

        for i in 0..len {
            if stack_len > 0 && Self::are_consecutive(bytes[stack_len - 1], bytes[i]) {
                stack_len -= 1;
            } else {
                bytes[stack_len] = bytes[i];
                stack_len += 1;
            }                
        }

        bytes.truncate(stack_len);

        String::from_utf8(bytes).unwrap()
    }
}
