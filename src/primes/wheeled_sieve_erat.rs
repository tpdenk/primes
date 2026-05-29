use crate::primes::sieve::Sieve;

use super::PrimeFinder;

include!(concat!(env!("OUT_DIR"), "/l1_cache.rs"));

pub struct WheeledSieveErat<const W: usize>;

impl<const W: usize> std::fmt::Debug for WheeledSieveErat<W> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "WheeledSieveErat<{}>", W)
    }
}

#[derive(Debug, Clone, Copy)]
struct WheelInfo {
    period: u128,
    size: usize,
}

#[derive(Debug, Clone, Copy, Default)]
struct PrimeInfo {
    value: u128,
    wheel_index: usize,
}

struct WheelInit {
    wheel: Vec<u128>,
    delta: Vec<usize>,
    info: WheelInfo,
}

impl<const W: usize> PrimeFinder for WheeledSieveErat<W> {
    fn is_prime(&self, n: u128) -> bool {
        Sieve::is_prime_impl(n)
    }

    fn nth_prime(&self, n: usize) -> u128 {
        let small_n = n <= W;
        let n_min = if small_n { n } else { W };

        let init = Self::wheel_init(n_min);
        if small_n {
            return init.wheel[1];
        }

        let n_rem = n - W;
        let sieve_bits = L1_CACHE_BYTES * 8;
        let sieve_div = (sieve_bits / init.info.period as usize).max(1);
        let sieve_align = sieve_div * init.info.period as usize;

        let sieve_max = Self::bound(n as u128);
        let num_primes = Self::sqrt_ish(sieve_max);
        let pi_align = 2 * sieve_align / (Self::log_ish(sieve_align as u128) as usize).max(1) + 8;
        let alloc_len = (num_primes as usize).max(pi_align);

        let mut sieve_segm = vec![0u64; sieve_align.div_ceil(64)];
        let mut primes = vec![PrimeInfo::default(); alloc_len];

        let mut primes_len = Self::sieve_init(&mut primes, &mut sieve_segm, sieve_align, &init);
        let mut sieve_collect_base = sieve_align as u128;

        while primes_len <= n_rem {
            let base_sqr = sieve_collect_base.saturating_mul(sieve_collect_base);
            if base_sqr >= sieve_max {
                break;
            }

            Self::sieve_segm_fn(
                &mut primes[..primes_len],
                &mut sieve_segm,
                sieve_align,
                sieve_collect_base,
                &init,
            );
            primes_len = Self::collect_primes(
                &mut primes,
                primes_len,
                &sieve_segm,
                sieve_align,
                sieve_collect_base,
                &init,
            );
            sieve_collect_base += sieve_align as u128;
        }

        if primes_len > n_rem {
            return primes[n_rem].value;
        }

        let mut n_redux = n_rem - primes_len;
        let mut sieve_base = sieve_collect_base;

        loop {
            Self::sieve_segm_fn(
                &mut primes[..primes_len],
                &mut sieve_segm,
                sieve_align,
                sieve_base,
                &init,
            );
            if let Some(prime) =
                Self::find_prime(&sieve_segm, sieve_align, &mut n_redux, sieve_base, &init)
            {
                return prime;
            }
            sieve_base += sieve_align as u128;
        }
    }
}

impl<const W: usize> WheeledSieveErat<W> {
    #[inline]
    fn bound(n: u128) -> u128 {
        if n < 2 {
            4
        } else {
            n * (Self::log_ish(n) + Self::log_ish(Self::log_ish(n)))
        }
    }

    #[inline]
    fn log_ish(n: u128) -> u128 {
        128 - n.leading_zeros() as u128
    }

    #[inline]
    fn sqrt_ish(n: u128) -> u128 {
        1 << ((129 - n.leading_zeros() as u128) / 2)
    }

    #[inline]
    fn set_bit(sieve: &mut [u64], idx: usize) {
        sieve[idx >> 6] |= 1 << (idx & 0x3f);
    }

    #[inline]
    fn get_bit(sieve: &[u64], idx: usize) -> bool {
        (sieve[idx >> 6] & (1 << (idx & 0x3f))) != 0
    }

    #[inline]
    fn next_mod(x: usize, m: usize) -> usize {
        let x1 = x + 1;
        if x1 == m { 0 } else { x1 }
    }

    #[inline]
    fn ceil_udiv(a: u128, b: u128) -> u128 {
        a.wrapping_add(b.wrapping_sub(1)) / b
    }

    fn wheel_extend(new_wheel: &mut [u128], wheel: &[u128], info: WheelInfo) -> WheelInfo {
        let w_arr = &wheel[1..];
        let n_arr = &mut new_wheel[1..];

        let prime = w_arr[0];
        let new_period = info.period * prime;
        let new_size = info.size * (prime as usize - 1);
        let elim_main = prime * prime;

        let mut new_idx = 0;
        let mut w_idx = if info.size > 1 { 1 } else { 0 };
        let mut w_roll = if info.size > 1 { 0 } else { info.period };
        let mut elim_idx = 0;
        let mut elim = elim_main;

        while new_idx < new_size {
            if w_idx == info.size {
                w_roll += info.period;
                w_idx = 0;
            }
            let v = w_arr[w_idx] + w_roll;
            w_idx += 1;

            if v < elim {
                n_arr[new_idx] = v;
                new_idx += 1;
            } else {
                elim_idx += 1;
                elim = w_arr[elim_idx] * prime;
            }
        }
        WheelInfo {
            period: new_period,
            size: new_size,
        }
    }

    fn wheel_init(iteration: usize) -> WheelInit {
        let mut buf0: Vec<u128> = vec![1, 2];
        let mut buf1: Vec<u128> = vec![1];

        let mut info = WheelInfo { period: 1, size: 1 };
        let mut use_buf0 = true;

        for _ in 0..iteration {
            if use_buf0 {
                let prime = buf0[1];
                let next_size = info.size * (prime as usize - 1);
                buf1.resize(next_size + 1, 0);
                info = Self::wheel_extend(&mut buf1, &buf0, info);
            } else {
                let prime = buf1[1];
                let next_size = info.size * (prime as usize - 1);
                buf0.resize(next_size + 1, 0);
                info = Self::wheel_extend(&mut buf0, &buf1, info);
            }
            use_buf0 = !use_buf0;
        }

        let wheel = if use_buf0 { buf0 } else { buf1 };
        let mut delta = vec![0usize; info.size];
        let mut prev = 1;

        for i in 0..info.size {
            let next = wheel[i + 1];
            delta[i] = (next - prev) as usize;
            prev = next;
        }

        WheelInit { wheel, delta, info }
    }

    fn sieve_init(
        primes: &mut [PrimeInfo],
        sieve: &mut [u64],
        align: usize,
        init: &WheelInit,
    ) -> usize {
        sieve.fill(0);
        Self::set_bit(sieve, 1);

        let wheel = &init.wheel[1..];
        let delta = &init.delta;
        let info = init.info;

        let mut prime = wheel[0];
        let mut p_delta_idx = 1;
        let mut p_idx = 0;
        let align_u = align as u128;

        while prime < align_u {
            let mut c = prime * prime;
            let mut d_idx = p_delta_idx;

            while c < align_u {
                Self::set_bit(sieve, c as usize);
                c += (delta[d_idx] as u128) * prime;
                d_idx = Self::next_mod(d_idx, info.size);
            }

            primes[p_idx] = PrimeInfo {
                value: prime,
                wheel_index: p_delta_idx,
            };
            p_idx += 1;

            loop {
                prime += delta[p_delta_idx] as u128;
                p_delta_idx = Self::next_mod(p_delta_idx, info.size);
                if !Self::get_bit(sieve, prime as usize) {
                    break;
                }
            }
        }
        p_idx
    }

    fn collect_primes(
        primes: &mut [PrimeInfo],
        mut p_idx: usize,
        sieve: &[u64],
        align: usize,
        base: u128,
        init: &WheelInit,
    ) -> usize {
        let delta = &init.delta;
        let size = init.info.size;
        let mut d_idx = 0;
        let mut s_idx = 1;

        while s_idx < align {
            if !Self::get_bit(sieve, s_idx) {
                primes[p_idx] = PrimeInfo {
                    value: base + s_idx as u128,
                    wheel_index: d_idx,
                };
                p_idx += 1;
            }
            s_idx += delta[d_idx];
            d_idx = Self::next_mod(d_idx, size);
        }
        p_idx
    }

    fn sieve_segm_fn(
        primes: &mut [PrimeInfo],
        sieve: &mut [u64],
        align: usize,
        base: u128,
        init: &WheelInit,
    ) {
        sieve.fill(0);
        let wheel = &init.wheel;
        let delta = &init.delta;
        let period = init.info.period;
        let size = init.info.size;
        let align_u = align as u128;

        for p in primes {
            let prime = p.value;
            let mut d_idx = p.wheel_index;

            let p_wheel = wheel[d_idx];
            let base_div = Self::ceil_udiv(base, prime);
            let base_div_diff = base_div.wrapping_sub(p_wheel);
            let quot = Self::ceil_udiv(base_div_diff, period)
                .wrapping_mul(period)
                .wrapping_add(p_wheel);

            let mut idx = quot.wrapping_mul(prime).wrapping_sub(base);

            while idx < align_u {
                Self::set_bit(sieve, idx as usize);
                idx += (delta[d_idx] as u128) * prime;
                d_idx = Self::next_mod(d_idx, size);
            }
            p.wheel_index = d_idx;
        }
    }

    fn find_prime(
        sieve: &[u64],
        align: usize,
        count: &mut usize,
        base: u128,
        init: &WheelInit,
    ) -> Option<u128> {
        let delta = &init.delta;
        let size = init.info.size;
        let mut d_idx = 0;
        let mut s_idx = 1;

        while s_idx < align {
            if !Self::get_bit(sieve, s_idx) {
                if *count == 0 {
                    return Some(base + s_idx as u128);
                }
                *count -= 1;
            }
            s_idx += delta[d_idx];
            d_idx = Self::next_mod(d_idx, size);
        }
        None
    }
}
