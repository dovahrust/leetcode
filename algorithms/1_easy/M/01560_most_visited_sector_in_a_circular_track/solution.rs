impl Solution {
    pub fn most_visited(n: i32, rounds: Vec<i32>) -> Vec<i32> {
        if rounds.is_empty() { return (1..=n).collect::<Vec<i32>>(); }

        let first = rounds[0];
        let last = *rounds.last().unwrap();

        if first <= last {
            (first..=last).collect::<Vec<i32>>()
        } else {
            (1..=last).chain(first..=n).collect::<Vec<i32>>()
        }
    }
}
