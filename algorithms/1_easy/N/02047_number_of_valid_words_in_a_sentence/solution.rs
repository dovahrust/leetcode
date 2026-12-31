impl Solution {
    #[inline(always)]
    fn is_lower(b: u8) -> bool {
        b >= b'a' && b <= b'z'
    }

    #[inline(always)]
    fn is_punctuation(b: u8) -> bool {
        b == b'.' || b == b'!' || b == b','
    }

    #[inline(always)]
    fn is_valid_word(bytes: &[u8]) -> bool {
        let len = bytes.len();

        if len > 1 && !Self::is_lower(bytes[0]) { return false; }

        if !(Self::is_lower(bytes[len - 1]) || Self::is_punctuation(bytes[len - 1])) {
            return false;
        }

        let mut seen_hyphen = false;

        for i in 1..(len - 1) {
            match bytes[i] {
                b'a'..= b'z' => {},
                b'-' => {
                    if seen_hyphen { return false; }

                    seen_hyphen = true;

                    if !Self::is_lower(bytes[i - 1]) || !Self::is_lower(bytes[i + 1]) {
                        return false;
                    }
                },
                _ => {
                    return false;
                }
            }
        }

        true
    }

    pub fn count_valid_words(sentence: String) -> i32 {
        sentence
            .split_whitespace()
            .into_iter()
            .filter(|w| Self::is_valid_word(w.as_bytes()))
            .count() as i32
    }
}
