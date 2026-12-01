struct DS {
    parents: Vec<usize>,
    sizes: Vec<usize>,
    components: usize,
}

impl DS {
    fn new(n: usize) -> Self {
        Self {
            parents: (0..n).collect(),
            sizes: vec![1; n],
            components: n,
        }
    }

    fn find_parent(&mut self, mut u: usize) -> usize {
        while u != self.parents[u] {
            self.parents[u] = self.parents[self.parents[u]];
            u = self.parents[u];
        }
        u
    }

    fn merge(&mut self, u: usize, v: usize) {
        let pu = self.find_parent(u);
        let pv = self.find_parent(v);

        if pu == pv { return; }

        let (big, small) = if self.sizes[pu] > self.sizes[pv] { (pu, pv) } else { (pv, pu) };

        self.sizes[big] += self.sizes[small];
        self.parents[small] = big;
        self.components -= 1;
    }
}

impl Solution {
    pub fn count_pairs(n: i32, edges: Vec<Vec<i32>>) -> i64 {
        let n = n as usize;
        let mut ds = DS::new(n as usize);
        for e in edges {
            let (u, v) = (e[0] as usize, e[1] as usize);

            ds.merge(u, v);
        }

        let mut res: i64 = 0;
        let mut remains: i64 = n as i64;

        for u in 0..n {
            let pu = ds.find_parent(u);

            if u != pu { continue; }

            let su = ds.sizes[u] as i64;
            remains -= su;

            res += remains * su;
        }

        res
    }
}
