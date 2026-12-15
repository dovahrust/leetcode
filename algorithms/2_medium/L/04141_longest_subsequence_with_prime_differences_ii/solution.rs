use std::sync::OnceLock;


const MAX_ALLOWED_DIFF: usize = 10_000_000;
static IS_PRIMES: OnceLock<Vec<bool>> = OnceLock::new();

fn init_is_primes(n: usize) -> Vec<bool> {
    if n <= 1 { return  vec![false; n + 1]; }

    let mut is_prime = vec![true; n + 1];
    is_prime[0] = false;
    is_prime[1] = false;

    let sqrt = (n + 1).isqrt();

    for i in 2..=sqrt {
        if is_prime[i] {
            for j in ((i * 2)..=n).step_by(i) {
                is_prime[j] = false;
            }
        }
    }

    is_prime
}

fn get_primes() -> &'static [bool] {
    IS_PRIMES.get_or_init(|| {
        init_is_primes(MAX_ALLOWED_DIFF)
    })
}

impl Solution {
    pub fn longest_good_subsequence(nums: Vec<i32>) -> i32 {
        let len = nums.len();
        let mut arr = vec![1_usize; len];
        let is_prime = get_primes();

        for i in 0..len {
            for j in (i + 1)..len {
                let diff = (nums[i] - nums[j]).abs() as usize;
                debug_assert!(diff <= MAX_ALLOWED_DIFF);

                if is_prime[diff] {
                    arr[j] = arr[j].max(arr[i] + 1);
                }
            }
        }

        arr.into_iter().max().unwrap().try_into().unwrap()
    }
}
