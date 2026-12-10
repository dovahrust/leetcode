impl Solution {
    #[inline(always)]
    fn sum(b1: &[u8], b2: &[u8], buff: &mut Vec<u8>) {
        buff.clear();

        let mut i1: isize = b1.len() as isize - 1;
        let mut i2: isize = b2.len() as isize - 1;
        let mut carry: u8 = 0;

        while i1 >= 0 && i2 >= 0 {
            let x = b1[i1 as usize] - b'0';
            let y = b2[i2 as usize] - b'0';

            let mut sum = x + y + carry;

            if sum >= 10 {
                sum -= 10;
                carry = 1;
            } else {
                carry = 0;
            }

            buff.push(sum + b'0');
            i1 -= 1;
            i2 -= 1;
        }

        while i1 >= 0 {
            let x = b1[i1 as usize] - b'0';

            let mut sum = x + carry;

            if sum >= 10 {
                sum -= 10;
                carry = 1;
            } else {
                carry = 0;
            }

            buff.push(sum + b'0');
            i1 -= 1;
        }

        while i2 >= 0 {
            let y = b2[i2 as usize] - b'0';

            let mut sum = y + carry;

            if sum >= 10 {
                sum -= 10;
                carry = 1;
            } else {
                carry = 0;
            }

            buff.push(sum + b'0');
            i2 -= 1;
        }

        if carry != 0 { buff.push(carry + b'0'); }

        buff.reverse();
    }

    fn dfs(b1: &[u8], b2: &[u8], b3: &[u8], buff: &mut Vec<u8>) -> bool {
        let (n1, n2, n3) = (b1.len(), b2.len(), b3.len());

        if n3 == 0 { return true; }

        if n1 > 1 && b1[0] == b'0' { return false; }
        if n2 > 1 && b2[0] == b'0' { return false; }

        if n1 > n3 || n2 > n3 { return false; }

        Self::sum(b1, b2, buff);

        if buff.len() > n3 { return false; }

        let buff_len = buff.len();

        if &b3[0..buff_len] == &buff[..] {
            Self::dfs(b2, &b3[0..buff_len], &b3[buff_len..], buff)
        } else {
            false
        }
    }

    pub fn is_additive_number(num: String) -> bool {
        if num.len() < 3 { return false; }

        let b = num.as_bytes();
        let len = b.len();
        let mut buff: Vec<u8> = Vec::with_capacity(len + 1);

        for i in 0..=(len - 3) {
            for j in (i + 1)..=(len - 2) {
                if Self::dfs(&b[0..=i], &b[(i + 1)..=j], &b[(j + 1)..len], &mut buff) {
                    return true;
                }
            }
        }

        false
    }
}
