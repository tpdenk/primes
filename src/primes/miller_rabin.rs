use super::PrimeFinder;
use rand::RngExt;

#[derive(Debug)]
pub struct MillerRabin;

impl MillerRabin {
    pub fn test(a: u128, p: u128) -> bool {
        let p_minus_1 = p - 1;
        let s = p_minus_1.trailing_zeros();
        let d = p_minus_1 >> s;

        let mut x = Self::pow_mod(a, d, p);

        if x == 1 || x == p_minus_1 {
            return true;
        }

        for _ in 0..s - 1 {
            x = Self::mul_mod(x, x, p);

            if x == p_minus_1 {
                return true;
            }
        }

        false
    }

    fn pow_mod(base: u128, mut exp: u128, modulus: u128) -> u128 {
        let mut pow = 1;
        let mut sqr = base;

        while exp > 0 {
            if exp & 1 == 1 {
                pow = Self::mul_mod(pow, sqr, modulus);
            }
            sqr = Self::mul_mod(sqr, sqr, modulus);
            exp >>= 1;
        }

        pow
    }

    fn mul_mod(a: u128, b: u128, modulus: u128) -> u128 {
        a * b % modulus
    }
}

impl PrimeFinder for MillerRabin {
    fn is_prime(&self, n: u128) -> bool {
        if n <= 3 {
            return n >= 2;
        }

        if n.is_multiple_of(2) {
            return false;
        }

        let mut rng = rand::rng();
        for _ in 0..8 {
            let a = rng.random_range(2..n);
            if !Self::test(a, n) {
                return false;
            }
        }
        true
    }
}
