impl Solution {
    pub fn maximum_population(logs: Vec<Vec<i32>>) -> i32 {
        const MIN_YEAR: usize = 1950;
        const MAX_YEAR: usize = 2050;

        let mut datas: [usize; MAX_YEAR - MIN_YEAR + 1] = [0; MAX_YEAR - MIN_YEAR + 1];

        for l in logs {
            let (b, d) = (l[0] as usize, l[1] as usize);

            datas[b - MIN_YEAR] += 1;
            datas[d - MIN_YEAR] -= 1;
        }

        let mut max = 0;
        let mut max_ofs = 0;
        let mut curr = 0;

        for (ofs, data) in datas.into_iter().enumerate() {
            curr += data;

            if curr > max {
                max = curr;
                max_ofs = ofs;
            }
        }

        (max_ofs + MIN_YEAR) as i32
    }
}
