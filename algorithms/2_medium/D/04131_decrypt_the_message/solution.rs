impl Solution {
    pub fn decrypt_message(s: String) -> String {
        let mut res: Vec<u8> = Vec::with_capacity(s.len());

        for token in s.split_whitespace() {
            let (p1, p2) = token.split_once('#').unwrap();
            let shift = p2.parse::<i32>().unwrap() % 26;

            for &b in p1.as_bytes() {
                let mut curr = (b - b'a') as i32;
                curr = ((curr - shift) + 26) % 26;
                res.push((curr as u8) + b'a');
            }
            
            res.push(b' ');
        }

        res.pop();

        String::from_utf8(res).unwrap()
    }
}
