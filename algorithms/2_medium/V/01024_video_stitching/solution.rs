impl Solution {
    pub fn video_stitching(mut clips: Vec<Vec<i32>>, time: i32) -> i32 {
        clips.sort_unstable_by(|a, b| a[0].cmp(&b[0]));

        if clips.is_empty() || clips[0][0] != 0 { return -1; }

        let (mut ps, mut pe): (i32, i32) = (-1, 0);
        let mut cnt: i32 = 0;

        for c in clips {
            let (s, e) = (c[0], c[1]);

            if s > pe { return -1;  }

            if s <= ps {
                pe = pe.max(e);
            } else if e >= pe {
                ps = pe;
                pe = e;
                cnt += 1;
            }

            if pe >= time { return cnt; }
        }

        -1
    }
}
