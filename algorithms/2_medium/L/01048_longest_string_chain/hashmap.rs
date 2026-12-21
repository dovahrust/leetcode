use std::collections::HashMap;

impl Solution {
    fn dfs(tmp: &mut Vec<u8>, idx: usize, w: &[u8], hashmap: &HashMap<&[u8], usize>) -> usize {
        if tmp.len() == w.len() { return 1; }

        if idx == w.len() {
            return 1 + *hashmap.get(&tmp[..]).unwrap_or(&0);
        }

        if idx == tmp.len() {
            tmp.push(w[idx]);
            let keep = Self::dfs(tmp, idx + 1, w, hashmap);
            tmp.pop();
            let skip = Self::dfs(tmp, idx + 1, w, hashmap);

            keep.max(skip)
        } else {
            tmp.push(w[idx]);
            let keep = Self::dfs(tmp, idx + 1, w, hashmap);
            tmp.pop();

            keep
        }
    }

    pub fn longest_str_chain(mut words: Vec<String>) -> i32 {
        words.sort_unstable_by_key(|w| w.len());

        let mut hashmap: HashMap<&[u8], usize> = HashMap::with_capacity(5 * words.len());
        let mut tmp: Vec<u8> = Vec::with_capacity(words.last().unwrap().len());

        for w in &words {
            let curr = Self::dfs(&mut tmp, 0, w.as_bytes(), &hashmap);
            hashmap.insert(w.as_bytes(), curr);
        }

        hashmap.values().copied().max().unwrap().try_into().unwrap()
    }
}
