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
    pub fn reachable_nodes(n: i32, edges: Vec<Vec<i32>>, restricted: Vec<i32>) -> i32 {
        let n = n as usize;
        let mut ds = DS::new(n);
        let mut is_valid = vec![true; n];

        for r in restricted { is_valid[r as usize] = false; }

        for e in edges {
            let (u, v) = (e[0] as usize, e[1] as usize);
            if is_valid[u] && is_valid[v] {
                ds.merge(u, v);
            }
        }

        let parent_0 = ds.find_parent(0);

        ds.sizes[parent_0].try_into().unwrap()
    }
}
