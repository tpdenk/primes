use crate::primes::{PrimeFinder, sieve::Sieve};

include!(concat!(env!("OUT_DIR"), "/l1_cache.rs"));

pub struct Legendre<const W: usize>;

impl<const W: usize> std::fmt::Debug for Legendre<W> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Legendre<{}>", W)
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

#[derive(Debug, Clone, Copy, Default)]
struct PrimorialInfo {
    value: u128,
    totient: u128,
}

struct WheelInit {
    wheel: Vec<u128>,
    delta: Vec<usize>,
    info: WheelInfo,
}

// phi(x, a) depends only on x and the first a primes — it is independent of W,
// so a single global cache works for every instantiation of Legendre<W>.
static PHI_TABLE: std::sync::RwLock<[[u128; 30030]; 7]> = std::sync::RwLock::new([[0; 30030]; 7]);
static PRIMORIAL_TABLE: std::sync::RwLock<[PrimorialInfo; 7]> = std::sync::RwLock::new(
    [PrimorialInfo {
        value: 0,
        totient: 0,
    }; 7],
);

impl<const W: usize> PrimeFinder for Legendre<W> {
    fn is_prime(&self, n: u128) -> bool {
        Sieve::is_prime_impl(n)
    }

    fn nth_prime(&self, n: usize) -> u128 {
        let mut small_primes = vec![0u128; W];
        let small_n = n < W;
        let init = Self::wheel_init(&mut small_primes, W);

        if small_n {
            return small_primes[n];
        }

        let n_rem = n - W;
        let sieve_bits = L1_CACHE_BYTES * 8;
        let sieve_div = (sieve_bits / init.info.period as usize).max(1);
        let sieve_align = sieve_div * init.info.period as usize;

        let sieve_max = Self::bound(n as u128);
        let num_primes = Self::sqrt_ish(sieve_max) as usize;
        let pi_align = 2 * sieve_align / (Self::log_ish(sieve_align as u128) as usize).max(1) + 8;
        let alloc_len = num_primes.max(pi_align);

        let mut sieve_segm = vec![0u64; sieve_align.div_ceil(64)];
        let mut primes = vec![PrimeInfo::default(); alloc_len];

        let mut primes_len = Self::sieve_init(&mut primes, &mut sieve_segm, sieve_align, &init);
        let mut sieve_collect_base = sieve_align as u128;

        while primes_len <= n_rem {
            if primes_len < num_primes {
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
                    num_primes,
                    &sieve_segm,
                    sieve_align,
                    sieve_collect_base,
                    &init,
                );
                sieve_collect_base += sieve_align as u128;
            } else {
                break;
            }
        }

        if primes_len > n_rem {
            return primes[n_rem].value;
        }

        let sieve_skip = Self::lower_bound(n, sieve_align);
        let sieve_skip_m1 = sieve_skip.saturating_sub(1);

        Self::prime_info_fastforward(&mut primes[..primes_len], sieve_skip, &init);
        let num_primes_skipped = Self::pi(sieve_skip_m1, &small_primes, &primes[..primes_len]);

        let mut n_redux = n - num_primes_skipped;
        let mut sieve_base = sieve_skip;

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

impl<const W: usize> Legendre<W> {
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

    // x87 fyl2x: st(0) = st(1) * log2(st(0)). With st(1) = ln(2) this yields ln(x).
    #[inline]
    fn ln(x: f64) -> f64 {
        let mut result: f64 = 0.0;
        let ln2: f64 = std::f64::consts::LN_2;
        unsafe {
            core::arch::asm!(
                "fld qword ptr [{ln2_ptr}]",
                "fld qword ptr [{x_ptr}]",
                "fyl2x",
                "fstp qword ptr [{out_ptr}]",
                ln2_ptr = in(reg) &ln2,
                x_ptr = in(reg) &x,
                out_ptr = in(reg) &mut result,
                options(nostack),
            );
        }
        result
    }

    #[inline]
    fn sieve_prime_base_quotient(prime: u128, base: u128, p_wheel: u128, period: u128) -> u128 {
        let base_div = Self::ceil_udiv(base, prime);
        let base_div_diff = base_div.wrapping_sub(p_wheel);
        let quot_m = Self::ceil_udiv(base_div_diff, period);
        let quot_s = quot_m.wrapping_mul(period);
        quot_s.wrapping_add(p_wheel)
    }

    fn lower_bound(n: usize, segm_size: usize) -> u128 {
        if n == 0 {
            return 0;
        }
        let n_p1 = (n + 1) as f64;
        let log_n = Self::ln(n_p1);
        let log_log_n = Self::ln(log_n);
        let mul = n_p1 * (log_n + log_log_n - 1.5);
        let floor = (mul / (segm_size as f64)) as u128;
        floor * (segm_size as u128)
    }

    fn load_prime(small_primes: &[u128], primes: &[PrimeInfo], idx: usize) -> u128 {
        if idx < W {
            small_primes[idx]
        } else {
            primes[idx - W].value
        }
    }

    fn primorial(a: usize, small_primes: &[u128], primes: &[PrimeInfo]) -> PrimorialInfo {
        let cached = { PRIMORIAL_TABLE.read().unwrap()[a] };
        if cached.value != 0 {
            return cached;
        }

        if a == 0 {
            return PrimorialInfo {
                value: 1,
                totient: 1,
            };
        }

        let a_m1 = a - 1;
        let prev = Self::primorial(a_m1, small_primes, primes);
        let prime = Self::load_prime(small_primes, primes, a_m1);

        let new_struct = PrimorialInfo {
            value: prev.value * prime,
            totient: prev.totient * (prime - 1),
        };

        let mut table = PRIMORIAL_TABLE.write().unwrap();
        table[a] = new_struct;
        new_struct
    }

    fn phi(x: u128, a: usize, small_primes: &[u128], primes: &[PrimeInfo]) -> usize {
        if a >= 7 {
            return Self::phi_compute(x, a, small_primes, primes);
        }

        let primorial = Self::primorial(a, small_primes, primes);
        let x_div = x / primorial.value;
        let x_mod = (x % primorial.value) as usize;

        let cache_load = { PHI_TABLE.read().unwrap()[a][x_mod] };

        let phi_val = if cache_load == 0 {
            let computed = Self::phi_compute(x_mod as u128, a, small_primes, primes) as u128;
            let mut table = PHI_TABLE.write().unwrap();
            table[a][x_mod] = computed;
            computed
        } else {
            cache_load
        };

        (phi_val + x_div * primorial.totient) as usize
    }

    fn phi_compute(x: u128, a: usize, small_primes: &[u128], primes: &[PrimeInfo]) -> usize {
        let mut phi_val = x as usize;
        for k in 0..a {
            let p_k = Self::load_prime(small_primes, primes, k);
            let x_div = x / p_k;
            if x_div == 0 {
                break;
            }

            let phi_rec = Self::phi(x_div, k, small_primes, primes);
            if phi_rec == 1 {
                let mut tally = phi_val;
                for l in k..a {
                    tally -= 1;
                    let p_l = Self::load_prime(small_primes, primes, l + 1);
                    if p_l > x {
                        break;
                    }
                }
                return tally;
            }
            phi_val -= phi_rec;
        }
        phi_val
    }

    fn pi(x: u128, small_primes: &[u128], primes: &[PrimeInfo]) -> usize {
        if x <= 1 {
            return 0;
        }

        let mut pi_y = primes.len() + W - 1;
        let mut y = Self::load_prime(small_primes, primes, pi_y);

        if x == y {
            return pi_y;
        }

        loop {
            let y2 = y * y;
            if y2 > x {
                let phi_x_y = Self::phi(x, pi_y, small_primes, primes);
                return phi_x_y + pi_y - 1;
            }
            let phi_y2_y = Self::phi(y2, pi_y, small_primes, primes);
            pi_y = phi_y2_y + pi_y - 1;
            y = y2;
        }
    }

    fn wheel_extend(new_wheel: &mut [u128], wheel: &[u128], info: WheelInfo) -> WheelInfo {
        let prime = wheel[1];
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
            let v = wheel[w_idx + 1] + w_roll;
            w_idx += 1;

            if v < elim {
                new_wheel[new_idx + 1] = v;
                new_idx += 1;
            } else {
                elim_idx += 1;
                elim = wheel[elim_idx + 1] * prime;
            }
        }
        WheelInfo {
            period: new_period,
            size: new_size,
        }
    }

    fn wheel_init(small_primes: &mut [u128], iteration: usize) -> WheelInit {
        let mut buf0: Vec<u128> = vec![1, 2];
        let mut buf1: Vec<u128> = vec![1];

        let mut info = WheelInfo { period: 1, size: 1 };
        let mut use_buf0 = true;

        for small_prime in small_primes.iter_mut().take(iteration) {
            if use_buf0 {
                *small_prime = buf0[1];
                let prime = buf0[1];
                let next_size = info.size * (prime as usize - 1);
                buf1.resize(next_size + 1, 0);
                info = Self::wheel_extend(&mut buf1, &buf0, info);
            } else {
                *small_prime = buf1[1];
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

        let wheel = &init.wheel;
        let delta = &init.delta;
        let info = init.info;

        let mut prime = wheel[1];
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

    fn prime_info_fastforward(primes: &mut [PrimeInfo], sieve_base: u128, init: &WheelInit) {
        let period = init.info.period;
        let size = init.info.size;

        for pi in primes.iter_mut() {
            let prime = pi.value;
            let mut best_idx = 0;
            let mut best_quotient =
                Self::sieve_prime_base_quotient(prime, sieve_base, init.wheel[0], period);

            for idx in 1..size {
                let p_wheel = init.wheel[idx];
                let quotient = Self::sieve_prime_base_quotient(prime, sieve_base, p_wheel, period);
                if quotient < best_quotient {
                    best_quotient = quotient;
                    best_idx = idx;
                }
            }
            pi.wheel_index = best_idx;
        }
    }

    fn collect_primes(
        primes: &mut [PrimeInfo],
        mut p_idx: usize,
        num_primes: usize,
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
                if p_idx == num_primes {
                    break;
                }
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
            let quot = Self::sieve_prime_base_quotient(prime, base, p_wheel, period);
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

#[cfg(test)]
mod tests {
    use super::Legendre;

    #[test]
    fn ln_matches_std() {
        for x in [
            2.0_f64,
            std::f64::consts::E,
            10.0,
            100.0,
            1e6,
            0.5,
            1.0,
            1.0001,
        ] {
            let asm = Legendre::<5>::ln(x);
            let std = x.ln();
            assert!((asm - std).abs() < 1e-12, "ln({x}): asm={asm} std={std}");
        }
    }
}
