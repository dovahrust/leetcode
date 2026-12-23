impl Solution {
    pub fn decode_ciphertext(encoded_text: String, rows: i32) -> String {
        if encoded_text.is_empty() { return String::default(); }

        let bytes = encoded_text.as_bytes();
        let rows = rows as usize;
        let cols = bytes.len() / rows;

        let mut i = 0;
        let mut j = 0;
        let mut res: Vec<u8> = Vec::with_capacity(bytes.len());

        loop {
            res.push(bytes[i * cols + j]);

            if i == 0 && j == cols - 1 { break; }

            i += 1;
            j += 1;

            if i == rows || j == cols {
                j = j - i + 1;
                i = 0;
            }
        }

        while let Some(&b) = res.last() && b == b' ' {
            res.pop();
        }

        String::from_utf8(res).unwrap()
    }
}
