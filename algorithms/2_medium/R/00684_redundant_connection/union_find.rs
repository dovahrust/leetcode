impl Solution {
    fn find_parent(parents: &mut [usize], mut u: usize) -> usize {
        while parents[u] != u {
            parents[u] =  parents[parents[u]];
            u = parents[u];
        }
        u
    }

    pub fn find_redundant_connection(edges: Vec<Vec<i32>>) -> Vec<i32> {
        let n = edges.len();
        let mut parents: Vec<usize> = (0..=n).collect();
        let mut size: Vec<usize> = vec![1; n + 1];

        for e in edges {
            let (u, v) = (e[0] as usize, e[1] as usize);

            let pu = Self::find_parent(&mut parents, u);
            let pv = Self::find_parent(&mut parents, v);

            if pu == pv { return e; }

            let (big, small) = if size[pu] >= size[pv] { (pu, pv) } else { (pv, pu) };
            parents[small] = big;
            size[big] += size[small];
        }

        unreachable!("invalid input")
    }
}
