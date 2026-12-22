impl Solution {
    pub fn add_spaces(s: String, spaces: Vec<i32>) -> String {
        if spaces.is_empty() { return s; }

        let mut res: Vec<u8> = Vec::with_capacity(s.len() + spaces.len());
        let mut spaces_iter = spaces.into_iter();
        let mut idx_push_space = spaces_iter.next().unwrap() as usize;

        for (i, &b) in s.as_bytes().iter().enumerate() {
            if i == idx_push_space {
                res.push(b' ');

                if let Some(val) = spaces_iter.next() {
                    idx_push_space = val as usize;
                } else {
                    res.extend_from_slice(&s.as_bytes()[i..]);
                    break;
                }
            }

            res.push(b);
        }

        String::from_utf8(res).unwrap()
    }
}
