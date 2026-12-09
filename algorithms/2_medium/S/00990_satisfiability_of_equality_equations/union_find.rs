impl Solution {
    fn find_parent(parents: &mut [usize], mut u: usize) -> usize {
        while u != parents[u] {
            parents[u] = parents[parents[u]];
            u = parents[u];
        }
        u
    }

    pub fn equations_possible(equations: Vec<String>) -> bool {
        let mut parents = [0_usize; 256];

        for i in 0..256 { parents[i] = i; }

        for e in &equations {
            let b = e.as_bytes();

            match b[1] {
                b'=' => {
                    let (u, v) = (b[0] as usize, b[3] as usize);
                    let pu = Self::find_parent(&mut parents, u);
                    let pv = Self::find_parent(&mut parents, v);
                    parents[pu] = pv;
                },
                _ => {},
            }
        }

        for e in &equations {
            let b = e.as_bytes();

            match b[1] {
                b'!' => {
                    let (u, v) = (b[0] as usize, b[3] as usize);
                    let pu = Self::find_parent(&mut parents, u);
                    let pv = Self::find_parent(&mut parents, v);
                    if pu == pv { return false; }
                },
                _ => {},
            }
        }

        true
    }
}
