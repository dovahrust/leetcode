impl Solution {
    pub fn mice_and_cheese(reward1: Vec<i32>, reward2: Vec<i32>, k: i32) -> i32 {
        let len = reward1.len();

        let mut diff: Vec<i32> = (0..len).map(|i| reward1[i] - reward2[i]).collect();
        diff.sort_unstable();

        let all_m2 = reward2.iter().sum::<i32>();

        all_m2 + diff[(len - k as usize)..].iter().sum::<i32>()
    }
}
