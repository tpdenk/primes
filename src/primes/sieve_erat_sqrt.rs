use super::PrimeFinder;
use super::sieve::Sieve;

#[derive(Debug)]
pub struct SieveEratSqrt;

impl PrimeFinder for SieveEratSqrt {
    fn is_prime(&self, n: u128) -> bool {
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

    fn nth_prime(&self, n: usize) -> u128 {
        let sieve_size = Sieve::upper_bound(n);
        let mut sieve = vec![0u128; sieve_size];
        let sieve_limit = (sieve_size << 7).isqrt() as u128;

        let mut p: u128 = 2;
        let mut count = n;

        loop {
            if count == 0 {
                return p;
            }

            let mut c = p * p;
            count -= 1;

            while p <= sieve_limit && ((c >> 7) as usize) < sieve_size {
                let chunk = (c >> 7) as usize;
                let bitmask = 1u128 << (c & 0x7f);
                sieve[chunk] |= bitmask;
                c += p;
            }

            p += 1;
            let mut chunk = (p >> 7) as usize;

            let mut word = sieve[chunk] | ((1u128 << (p & 0x7f)) - 1);

            while word == u128::MAX {
                chunk += 1;
                word = sieve[chunk];
            }

            p = ((chunk as u128) << 7) | (word.trailing_ones() as u128);
        }
    }
}
