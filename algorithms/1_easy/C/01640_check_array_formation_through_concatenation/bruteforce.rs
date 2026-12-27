impl Solution {
    pub fn can_form_array(arr: Vec<i32>, pieces: Vec<Vec<i32>>) -> bool {
        let a_len = arr.len();
        let p_len = pieces.len();
        let mut i: usize = 0;

        'main_loop: while i < a_len {
            for j in 0..p_len {
                if pieces[j][0] == arr[i] {
                    let pj_len = pieces[j].len();

                    if &pieces[j][..] != &arr[i..(i + pj_len)] { return false; }

                    i += pj_len;

                    continue 'main_loop;
                }
            }

            return false;
        }

        true
    }
}
