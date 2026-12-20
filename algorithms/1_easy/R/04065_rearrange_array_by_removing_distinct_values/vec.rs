impl Solution {
    pub fn rearrange_array(mut nums: Vec<i32>) -> Vec<i32> {
        nums.sort_unstable();
        let mut freqs: Vec<(i32, usize)> = nums.chunk_by(PartialEq::eq).map(|v| (v[0], v.len())).collect();

        nums.clear();

        while !freqs.is_empty() {
            freqs.retain_mut(|(num, freq)| {
                *freq -= 1;
                nums.push(*num);
                *freq > 0
            });
        }

        nums
    }
}
