struct OptimizedReverseTrie {
    arr: Vec<[isize; 26]>,
}

impl OptimizedReverseTrie {
    fn new() -> Self {
        Self {
            arr: vec![[-1; 26]],
        }
    }

    fn add_word(&mut self, w: &[u8]) {
        let mut curr: usize = 0;
        for &byte in w.iter().rev() {
            let idx = (byte - b'a') as usize;

            if self.arr[curr][idx] == -1 {
                self.arr[curr][idx] = self.arr.len() as isize;
                self.arr.push([-1; 26]);
            }

            curr = self.arr[curr][idx] as usize;
        }
    }

    fn dfs_sum_len_words_with_no_parent(&self, curr_idx: usize, curr_len: usize) -> usize {
        let mut sum_len_parents: usize = 0;
        let mut is_parent = true;

        for i in 0..26 {
            let next_idx = self.arr[curr_idx][i];
            if next_idx != -1 {
                is_parent = false;
                sum_len_parents += self.dfs_sum_len_words_with_no_parent(next_idx as usize, curr_len + 1);
            }
        }


        if is_parent { curr_len } else { sum_len_parents }
    }
}

impl Solution {
    pub fn minimum_length_encoding(words: Vec<String>) -> i32 {
       let mut trie = OptimizedReverseTrie::new();

        for w in words {
            trie.add_word(w.as_bytes());
        }

        const BASE_LEN: usize = 1; // for '#'
        trie.dfs_sum_len_words_with_no_parent(0, BASE_LEN).try_into().unwrap()
    }
}
