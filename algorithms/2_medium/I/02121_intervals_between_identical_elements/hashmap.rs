use std::collections::HashMap;

impl Solution {
    pub fn get_distances(arr: Vec<i32>) -> Vec<i64> {
        type FreqsSumidx = (i64, i64);

        let mut hm: HashMap<i32, FreqsSumidx> = HashMap::new();
        let mut res: Vec<i64> = vec![0; arr.len()];

        for (i, &v) in arr.iter().enumerate() {
            let i_i64: i64 = i.try_into().unwrap();
            if let Some(entity) = hm.get_mut(&v) {
                entity.0 += 1;
                entity.1 += i_i64;

                let &mut (freq, sum_idx) = entity;
                res[i] += (freq * i_i64 - sum_idx).abs();
            } else {
                hm.insert(v, (1, i_i64));
            }
        }

        hm.clear();

        for (i, &v) in arr.iter().enumerate().rev() {
            let i_i64: i64 = i.try_into().unwrap();
            if let Some(entity) = hm.get_mut(&v) {
                entity.0 += 1;
                entity.1 += i_i64;

                let &mut (freq, sum_idx) = entity;
                res[i] += (freq * i_i64 - sum_idx).abs();
            } else {
                hm.insert(v, (1, i_i64));
            }
        }

        res
    }
}
