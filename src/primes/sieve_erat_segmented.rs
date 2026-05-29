use super::PrimeFinder;
use super::sieve::Sieve;

include!(concat!(env!("OUT_DIR"), "/l1_cache.rs"));

#[derive(Debug)]
pub struct SieveEratSegmented;

impl SieveEratSegmented {
    const SEG_CHUNKS: usize = {
        let chunks = L1_CACHE_BYTES / 16;
        if chunks == 0 { 1 } else { chunks }
    };
    const SEG_BITS: u128 = (Self::SEG_CHUNKS * 128) as u128;

    fn sieve_init(sieve: &mut [u128; Self::SEG_CHUNKS]) {
        sieve.fill(0);
        sieve[0] = 3;

        let mut p = 2;
        while p * p < Self::SEG_BITS {
            let mut c = p * p;
            while c < Self::SEG_BITS {
                sieve[(c >> 7) as usize] |= 1 << (c & 0x7f);
                c += p;
            }
            loop {
                p += 1;
                if (sieve[(p >> 7) as usize] & (1 << (p & 0x7f))) == 0 {
                    break;
                }
            }
        }
    }

    fn collect_primes(primes: &mut Vec<u128>, sieve: &[u128; Self::SEG_CHUNKS], base: u128) {
        for (chunk_idx, &chunk) in sieve.iter().enumerate() {
            let mut c = chunk;
            for bit in 0..128 {
                if c & 1 == 0 {
                    primes.push(base + ((chunk_idx as u128) << 7) + bit);
                }
                c >>= 1;
            }
        }
    }

    fn sieve_segm(primes: &[u128], sieve: &mut [u128; Self::SEG_CHUNKS], base: u128) {
        sieve.fill(0);
        for &p in primes {
            let err = base % p;
            let mut idx = if err != 0 { p - err } else { 0 };
            while idx < Self::SEG_BITS {
                sieve[(idx >> 7) as usize] |= 1 << (idx & 0x7f);
                idx += p;
            }
        }
    }

    fn find_prime(sieve: &[u128; Self::SEG_CHUNKS], mut count: u128) -> Result<u128, u128> {
        for (chunk_idx, &chunk) in sieve.iter().enumerate() {
            let pcount = 128 - chunk.count_ones() as u128;

            if pcount > count {
                let mut c = chunk;
                for bit in 0..128 {
                    if c & 1 == 0 {
                        if count == 0 {
                            return Ok(((chunk_idx as u128) << 7) + bit);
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
    fn bound(n: u128) -> u128 {
        if n < 2 {
            return 4;
        }
        let log_n = Self::log_ish(n);
        n * (log_n + Self::log_ish(log_n))
    }

    #[inline(always)]
    fn log_ish(n: u128) -> u128 {
        128 - n.leading_zeros() as u128
    }

    #[inline(always)]
    fn sqrt_ish(n: u128) -> u128 {
        1 << ((129 - n.leading_zeros()) / 2)
    }
}

impl PrimeFinder for SieveEratSegmented {
    fn is_prime(&self, n: u128) -> bool {
        Sieve::is_prime_impl(n)
    }

    fn nth_prime(&self, n: usize) -> u128 {
        let max = Self::bound(n as u128);
        let num_primes = Self::sqrt_ish(max).max(Self::SEG_BITS);

        let mut primes = Vec::with_capacity(num_primes as usize);

        let mut sieve = [0u128; Self::SEG_CHUNKS];

        Self::sieve_init(&mut sieve);
        Self::collect_primes(&mut primes, &sieve, 0);

        let mut base = Self::SEG_BITS;

        loop {
            if (primes.len() as u128) > n as u128 {
                return primes[n];
            }
            if base.saturating_mul(base) >= max {
                break;
            }
            Self::sieve_segm(&primes, &mut sieve, base);
            Self::collect_primes(&mut primes, &sieve, base);
            base += Self::SEG_BITS;
        }

        let mut count = n as u128 - primes.len() as u128;
        loop {
            Self::sieve_segm(&primes, &mut sieve, base);
            match Self::find_prime(&sieve, count) {
                Ok(offset) => return base + offset,
                Err(remaining) => {
                    count = remaining;
                    base += Self::SEG_BITS;
                }
            }
        }
    }
}
