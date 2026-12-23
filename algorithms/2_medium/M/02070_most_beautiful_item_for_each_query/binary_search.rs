impl Solution {
    pub fn maximum_beauty(items: Vec<Vec<i32>>, queries: Vec<i32>) -> Vec<i32> {
        let mut items: Vec<(i32, i32)> = items.into_iter().map(|x| (x[0], x[1])).collect();

        items.sort_unstable();

        for i in 1..items.len() {
            items[i].1 = items[i].1.max(items[i - 1].1);
        }

        let mut shared_buff = queries;
        let len = shared_buff.len();

        for i in 0..len {
            let q = shared_buff[i];
            let pp = items.partition_point(|x| x.0 <= q);
            shared_buff[i] = if pp == 0 { 0 } else { items[pp - 1].1 };
        }

        shared_buff
    }
}
