impl Solution {
    fn find_parents(parents: &mut [u8], mut u: u8) -> u8 {
        while u != parents[u as usize] {
            parents[u as usize] = parents[parents[u as usize] as usize];
            u = parents[u as usize];
        }
        u
    }

    pub fn smallest_equivalent_string(s1: String, s2: String, base_str: String) -> String {
        let mut parents: [u8; 256] = [0; 256];

        for i in 0..=255 { parents[i] = i as u8; }

        let (b1, b2) = (s1.as_bytes(), s2.as_bytes());
        let n = b1.len();

        for i in 0..n {
            let pc1 = Self::find_parents(&mut parents, b1[i]);
            let pc2 = Self::find_parents(&mut parents, b2[i]);

            if pc1 == pc2 { continue; }

            let (small, big) = if pc1 > pc2 { (pc2, pc1) } else { (pc1, pc2) };

            parents[big as usize] = small;
        }

        let mut base_bytes = base_str.into_bytes();

        for byte in &mut base_bytes {
            *byte = Self::find_parents(&mut parents, *byte);
        }

        String::from_utf8(base_bytes).unwrap()
    }
}
