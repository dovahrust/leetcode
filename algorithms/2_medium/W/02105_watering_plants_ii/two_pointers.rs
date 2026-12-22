impl Solution {
    pub fn minimum_refill(plants: Vec<i32>, capacity_a: i32, capacity_b: i32) -> i32 {
        let len = plants.len() as isize;
        let mut lo = 0;
        let mut hi = len - 1;
        let mut cnt: usize = 0;
        let mut a: i32 = capacity_a;
        let mut b: i32 = capacity_b; 

        while lo < hi {
            if a < plants[lo as usize] {
                cnt += 1;
                a = capacity_a;
            }
            a -= plants[lo as usize];

            if b < plants[hi as usize] {
                cnt += 1;
                b = capacity_b;
            }
            b -= plants[hi as usize];

            lo += 1;
            hi -= 1;
        }

        if lo == hi {
            let mx = a.max(b);

            if plants[lo as usize] > mx {
                cnt += 1;
            }
        }

        cnt.try_into().unwrap()
    }
}
