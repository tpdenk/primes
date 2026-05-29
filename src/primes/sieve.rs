pub struct Sieve;

impl Sieve {
    #[inline(always)]
    pub fn upper_bound(n: usize) -> usize {
        let total = if n < 2 {
            4
        } else {
            let log_n = Self::log_ish(n as u128);
            let log_log_n = Self::log_ish(log_n);
            n as u128 * (log_n + log_log_n)
        };

        ((total + 127) >> 7) as usize
    }

    #[inline(always)]
    pub fn log_ish(n: u128) -> u128 {
        128 - n.leading_zeros() as u128
    }

    pub fn is_prime_impl(n: u128) -> bool {
        if n < 2 {
            return false;
        }
        let mut sieve = vec![true; (n + 1) as usize];
        sieve[0] = false;
        sieve[1] = false;

        for i in 2..=n.isqrt() {
            if sieve[i as usize] {
                for j in (i * i..=n).step_by(i as usize) {
                    sieve[j as usize] = false;
                }
            }
        }

        sieve[n as usize]
    }

    pub fn nth_prime_impl(n: usize, f: impl Fn(u128) -> u128) -> u128 {
        let sieve_size = Self::upper_bound(n);
        let mut sieve = vec![0u128; sieve_size];

        let mut p: u128 = 2;
        let mut count = n;

        loop {
            if count == 0 {
                return p;
            }

            let mut c = f(p);
            count -= 1;

            while ((c >> 7) as usize) < sieve_size {
                let chunk = (c >> 7) as usize;
                let bitmask = 1u128 << (c & 0x7f);
                sieve[chunk] |= bitmask;
                c += p;
            }

            loop {
                p += 1;
                let chunk = (p >> 7) as usize;
                let bitmask = 1u128 << (p & 0x7f);

                if sieve[chunk] & bitmask == 0 {
                    break;
                }
            }
        }
    }
}
