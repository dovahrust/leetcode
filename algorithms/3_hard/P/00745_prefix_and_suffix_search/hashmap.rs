use std::collections::HashMap;

struct WordFilter {
    map: HashMap<(usize, Vec<u8>), usize>,
}


/** 
 * `&self` means the method takes an immutable reference.
 * If you need a mutable reference, change it to `&mut self` instead.
 */
impl WordFilter {

    fn new(words: Vec<String>) -> Self {
        let size = words.iter().map(|x| 2 * x.len().pow(2)).sum::<usize>();
        let mut map: HashMap<(usize, Vec<u8>), usize> = HashMap::with_capacity(size);

        for (idx, w) in words.into_iter().enumerate() {
            let bytes = w.into_bytes();
            let len = bytes.len();
            for i in 1..=len {
                for j in 0..len {
                    let mut v = Vec::with_capacity(i + len - j);
                    v.extend_from_slice(&bytes[0..i]);
                    v.extend_from_slice(&bytes[j..len]);
                    *map.entry((i, v)).or_insert(0) = idx;
                }
            }
        }

        Self {
            map: map,
        }
    }

    fn f(&self, pref: String, suff: String) -> i32 {
        let i = pref.len();
        let mut bytes = pref.into_bytes();
        bytes.extend(suff.into_bytes());

        if let Some(&idx) = self.map.get(&(i, bytes)) {
            idx.try_into().unwrap()
        } else {
            -1
        }
    }
}

/**
 * Your WordFilter object will be instantiated and called as such:
 * let obj = WordFilter::new(words);
 * let ret_1: i32 = obj.f(pref, suff);
 */
