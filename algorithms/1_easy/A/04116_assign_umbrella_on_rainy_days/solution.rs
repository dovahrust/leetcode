impl Solution {
    pub fn assign_umbrella(rain: Vec<i32>) -> Vec<String> {
        let len = rain.len();
        let mut res: Vec<String> = Vec::with_capacity(rain.len());
        let mut a: usize = 0;
        let mut b: usize = 0;

        for i in 0..len {
            if rain[i] == 0 {
                res.push("None".to_string());
            } else if i + 1 == len || rain[i + 1] == 0 || b < a {
                res.push("Bob".to_string());
                b += 1;
            } else {
                res.push("Alice".to_string());
                a += 1;
            }
        }

        res
    }
}
