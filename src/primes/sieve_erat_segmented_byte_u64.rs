use super::PrimeFinder;
use super::sieve::Sieve;

include!(concat!(env!("OUT_DIR"), "/l1_cache.rs"));

#[derive(Debug)]
pub struct SieveEratSegmentedByteU64;

impl SieveEratSegmentedByteU64 {
    const SEG_BYTES: usize = L1_CACHE_BYTES;

    fn sieve_init(sieve: &mut [u8; Self::SEG_BYTES]) {
        sieve.fill(0);
        sieve[0] = 1;
        sieve[1] = 1;

        let mut p = 2;
        while p * p < Self::SEG_BYTES {
            if sieve[p] == 0 {
                let mut c = p * p;
                while c < Self::SEG_BYTES {
                    sieve[c] = 1;
                    c += p;
                }
            }
            p += 1;
        }
    }

    fn collect_primes(primes: &mut Vec<u64>, sieve: &[u8; Self::SEG_BYTES], base: u64) {
        for (i, &b) in sieve.iter().enumerate() {
            if b == 0 {
                primes.push(base + i as u64);
            }
        }
    }

    fn sieve_segm(primes: &[u64], sieve: &mut [u8; Self::SEG_BYTES], base: u64) {
        sieve.fill(0);
        for &p in primes {
            let p_usize = p as usize;
            let err = (base % p) as usize;
            let mut idx = if err != 0 { p_usize - err } else { 0 };
            while idx < Self::SEG_BYTES {
                sieve[idx] = 1;
                idx += p_usize;
            }
        }
    }

    fn find_prime(sieve: &[u8; Self::SEG_BYTES], mut count: u64) -> Result<u64, u64> {
        for (i, &b) in sieve.iter().enumerate() {
            if b == 0 {
                if count == 0 {
                    return Ok(i as u64);
                }
                count -= 1;
            }
        }
        Err(count)
    }

    #[inline(always)]
    fn bound(n: u64) -> u64 {
        if n < 2 {
            return 4;
        }
        let log_n = Self::log_ish(n);
        n * (log_n + Self::log_ish(log_n))
    }

    #[inline(always)]
    fn log_ish(n: u64) -> u64 {
        64 - n.leading_zeros() as u64
    }

    #[inline(always)]
    fn sqrt_ish(n: u64) -> u64 {
        1 << ((65 - n.leading_zeros()) / 2)
    }
}

impl PrimeFinder for SieveEratSegmentedByteU64 {
    fn is_prime(&self, n: u128) -> bool {
        Sieve::is_prime_impl(n)
    }

    fn nth_prime(&self, n: usize) -> u128 {
        let max = Self::bound(n as u64);
        let num_primes = Self::sqrt_ish(max).max(Self::SEG_BYTES as u64);

        let mut primes = Vec::with_capacity(num_primes as usize);

        let mut sieve = [0u8; Self::SEG_BYTES];

        Self::sieve_init(&mut sieve);
        Self::collect_primes(&mut primes, &sieve, 0);

        let mut base = Self::SEG_BYTES as u64;

        loop {
            if (primes.len() as u64) > n as u64 {
                return primes[n] as u128;
            }
            if base.saturating_mul(base) >= max {
                break;
            }
            Self::sieve_segm(&primes, &mut sieve, base);
            Self::collect_primes(&mut primes, &sieve, base);
            base += Self::SEG_BYTES as u64;
        }

        let mut count = n as u64 - primes.len() as u64;
        loop {
            Self::sieve_segm(&primes, &mut sieve, base);
            match Self::find_prime(&sieve, count) {
                Ok(offset) => return (base + offset) as u128,
                Err(remaining) => {
                    count = remaining;
                    base += Self::SEG_BYTES as u64;
                }
            }
        }
    }
}
