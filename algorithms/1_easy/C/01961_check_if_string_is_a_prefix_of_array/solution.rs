impl Solution {
    pub fn is_prefix_string(s: String, words: Vec<String>) -> bool {
        if s.is_empty() { return true; }

        let mut remain = s.as_bytes();

        for word in words {
            let w = word.as_bytes();

            if w.len() > remain.len() { return false; }

            if w == &remain[0..w.len()] { 
                remain = &remain[w.len()..];

                if remain.len() == 0 { return true; }
            } else {
                return false;
            }
        }

        false
    }
}
