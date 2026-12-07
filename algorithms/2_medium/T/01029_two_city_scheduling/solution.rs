impl Solution {
    pub fn two_city_sched_cost(costs: Vec<Vec<i32>>) -> i32 {
        let all_a = costs.iter().map(|c| c[0]).sum::<i32>();
        let mut diff = costs.iter().map(|c| c[1] - c[0]).collect::<Vec<i32>>();
        diff.sort_unstable();
        let half = costs.len() / 2;

        all_a + diff[0..half].iter().map(|x| *x).sum::<i32>()
    }
}
