impl Solution {
    #[inline(always)]
    fn init_freqs(freqs: &mut[usize], bytes: &[u8]) {
        for &b in bytes {
            freqs[b as usize] += 1;
        }
    }

    #[inline(always)]
    fn calc_condition3(freqs1: &[usize], freqs2: &[usize], total: usize) -> usize {
        let mut res = usize::MAX;
        
        for i in (b'a' as usize)..=(b'z' as usize) {
            res = res.min(total - (freqs1[i] + freqs2[i]));
        }

        res
    }

    #[inline(always)]
    fn calc_condition_less(freqs1: &[usize], freqs2: &[usize], total: usize) -> usize {
        let mut suff1 = freqs1[(b'b' as usize)..=(b'z' as usize)].iter().sum::<usize>();
        let mut pref2 = freqs2[b'a' as usize];
        let mut res = usize::MAX;

        for i in (b'b' as usize)..=(b'z' as usize) {
            res = res.min(total - (suff1 + pref2));
            suff1 -= freqs1[i];
            pref2 += freqs2[i];
        }

        res
    }

    pub fn min_characters(a: String, b: String) -> i32 {
        let a_len = a.len();
        let b_len = b.len();
        let total = a_len + b_len;

        let mut freqs_a: [usize; 256] = [0; 256];
        let mut freqs_b: [usize; 256] = [0; 256];

        Self::init_freqs(&mut freqs_a, a.as_bytes());
        Self::init_freqs(&mut freqs_b, b.as_bytes());

        Self::calc_condition3(&freqs_a, &freqs_b, total)
            .min(Self::calc_condition_less(&freqs_a, &freqs_b, total))
            .min(Self::calc_condition_less(&freqs_b, &freqs_a, total))
            .try_into()
            .unwrap()
    }
}
