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
    pub fn min_cost(n: i32, mut edges: Vec<Vec<i32>>, k: i32) -> i32 {
        assert!(k >= 1);
        let (n, k) = (n as usize, k as usize);

        if k >= n { return 0; }

        let mut ds = DS::new(n);
        edges.sort_unstable_by(|a, b| a[2].cmp(&b[2]));

        for e in edges {
            let (u, v, w) = (e[0] as usize, e[1] as usize, e[2]);
            ds.merge(u, v);

            if ds.components <= k { return w; }
        }

        unreachable!()
    }
}
