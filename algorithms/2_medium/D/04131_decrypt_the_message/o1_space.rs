impl Solution {
    pub fn decrypt_message(s: String) -> String {
        let len = s.len();
        let mut bytes = s.into_bytes();
        let mut stack_len: usize = 0;
        let mut i: usize = 0;

        loop {
            let j = i + bytes[i..].iter().position(|&b| b == b'#').unwrap();
            let k = j + 1 + bytes[(j + 1)..].iter().position(|&b| b == b' ').unwrap_or(len - j - 1);
            let shift = String::from_utf8_lossy(&bytes[(j + 1)..k]).parse::<i32>().unwrap() % 26;

            for idx in i..j {
                let mut curr = (bytes[idx] - b'a') as i32;
                curr = ((curr - shift) + 26) % 26;
                bytes[stack_len] = ((curr as u8) + b'a');
                stack_len += 1;
            }

            bytes[stack_len] = b' ';
            stack_len += 1;

            if k == len { break; }

            i = k + 1;
        }

        stack_len -= 1;
        bytes.truncate(stack_len);

        String::from_utf8(bytes).unwrap()
    }
}
