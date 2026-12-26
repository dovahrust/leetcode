impl Solution {
    pub fn number_of_arrays(differences: Vec<i32>, lower: i32, upper: i32) -> i32 {
        let max_allowed_range = (upper as i64) - (lower as i64) + 1;
        let mut min: i64 = 0;
        let mut max: i64 = 0;
        let mut curr: i64 = 0;

        for d in differences {
            curr += d as i64;
            min = min.min(curr);
            max = max.max(curr);

            if max - min + 1 > max_allowed_range { return 0; }
        }

        let range = max - min + 1;

        (max_allowed_range - range + 1).try_into().unwrap()
    }
}
