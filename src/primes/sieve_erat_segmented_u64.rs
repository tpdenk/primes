use super::PrimeFinder;
use super::sieve::Sieve;

include!(concat!(env!("OUT_DIR"), "/l1_cache.rs"));

#[derive(Debug)]
pub struct SieveEratSegmentedU64;

impl SieveEratSegmentedU64 {
    const SEG_CHUNKS: usize = {
        let chunks = L1_CACHE_BYTES / 8;
        if chunks == 0 { 1 } else { chunks }
    };
    const SEG_BITS: u64 = (Self::SEG_CHUNKS * 64) as u64;

    fn sieve_init(sieve: &mut [u64; Self::SEG_CHUNKS]) {
        sieve.fill(0);
        sieve[0] = 3;

        let mut p = 2;
        while p * p < Self::SEG_BITS {
            let mut c = p * p;
            while c < Self::SEG_BITS {
                sieve[(c >> 6) as usize] |= 1 << (c & 0x3f);
                c += p;
            }
            loop {
                p += 1;
                if (sieve[(p >> 6) as usize] & (1 << (p & 0x3f))) == 0 {
                    break;
                }
            }
        }
    }

    fn collect_primes(primes: &mut Vec<u64>, sieve: &[u64; Self::SEG_CHUNKS], base: u64) {
        for (chunk_idx, &chunk) in sieve.iter().enumerate() {
            let mut c = chunk;
            for bit in 0..64 {
                if c & 1 == 0 {
                    primes.push(base + ((chunk_idx as u64) << 6) + bit);
                }
                c >>= 1;
            }
        }
    }

    fn sieve_segm(primes: &[u64], sieve: &mut [u64; Self::SEG_CHUNKS], base: u64) {
        sieve.fill(0);
        for &p in primes {
            let err = base % p;
            let mut idx = if err != 0 { p - err } else { 0 };
            while idx < Self::SEG_BITS {
                sieve[(idx >> 6) as usize] |= 1 << (idx & 0x3f);
                idx += p;
            }
        }
    }

    fn find_prime(sieve: &[u64; Self::SEG_CHUNKS], mut count: u64) -> Result<u64, u64> {
        for (chunk_idx, &chunk) in sieve.iter().enumerate() {
            let pcount = 64 - chunk.count_ones() as u64;

            if pcount > count {
                let mut c = chunk;
                for bit in 0..64 {
                    if c & 1 == 0 {
                        if count == 0 {
                            return Ok(((chunk_idx as u64) << 6) + bit);
                        }
                        count -= 1;
                    }
                    c >>= 1;
                }
            }
            count -= pcount;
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

impl PrimeFinder for SieveEratSegmentedU64 {
    fn is_prime(&self, n: u128) -> bool {
        Sieve::is_prime_impl(n)
    }

    fn nth_prime(&self, n: usize) -> u128 {
        let max = Self::bound(n as u64);
        let num_primes = Self::sqrt_ish(max).max(Self::SEG_BITS);

        let mut primes = Vec::with_capacity(num_primes as usize);

        let mut sieve = [0u64; Self::SEG_CHUNKS];

        Self::sieve_init(&mut sieve);
        Self::collect_primes(&mut primes, &sieve, 0);

        let mut base = Self::SEG_BITS;

        loop {
            if (primes.len() as u64) > n as u64 {
                return primes[n] as u128;
            }
            if base.saturating_mul(base) >= max {
                break;
            }
            Self::sieve_segm(&primes, &mut sieve, base);
            Self::collect_primes(&mut primes, &sieve, base);
            base += Self::SEG_BITS;
        }

        let mut count = n as u64 - primes.len() as u64;
        loop {
            Self::sieve_segm(&primes, &mut sieve, base);
            match Self::find_prime(&sieve, count) {
                Ok(offset) => return (base + offset) as u128,
                Err(remaining) => {
                    count = remaining;
                    base += Self::SEG_BITS;
                }
            }
        }
    }
}
