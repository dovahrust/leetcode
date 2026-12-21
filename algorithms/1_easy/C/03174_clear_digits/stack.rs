impl Solution {
    pub fn clear_digits(s: String) -> String {
        let mut bytes = s.into_bytes();
        let len = bytes.len();
        let mut stack_len: usize = 0;

        for i in 0..len {
            if stack_len == 0 ||
                (bytes[stack_len - 1] >= b'0' && bytes[stack_len - 1] <= b'9') ||
                (!(bytes[i] >= b'0' && bytes[i] <= b'9'))
            {
                bytes[stack_len] = bytes[i];
                stack_len += 1;
            } else {
                stack_len -= 1;
            }
        }

        bytes.truncate(stack_len);
        String::from_utf8(bytes).unwrap()
    }
}
