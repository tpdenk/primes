use super::PrimeFinder;
use super::miller_rabin::MillerRabin;
use rand::RngExt;

#[derive(Debug)]
pub struct MillerRabinMagic;

impl PrimeFinder for MillerRabinMagic {
    fn is_prime(&self, n: u128) -> bool {
        if n <= 3 {
            return n >= 2;
        }

        if n.is_multiple_of(2) {
            return false;
        }

        if n < 5329 {
            return MillerRabin::test(377687, n);
        } else if n < 19_471_033 {
            if !MillerRabin::test(2, n) {
                return false;
            }
            return n == 299417 || MillerRabin::test(299417, n);
        } else if n < 4_759_123_141 {
            if !MillerRabin::test(2, n) {
                return false;
            }
            if !MillerRabin::test(7, n) {
                return false;
            }
            return MillerRabin::test(61, n);
        } else if n < 1_122_004_669_633 {
            if !MillerRabin::test(2, n) {
                return false;
            }
            if !MillerRabin::test(13, n) {
                return false;
            }
            if !MillerRabin::test(23, n) {
                return false;
            }
            return MillerRabin::test(1662803, n);
        }

        let mut rng = rand::rng();
        for _ in 0..8 {
            let a = rng.random_range(2..n);
            if !MillerRabin::test(a, n) {
                return false;
            }
        }
        true
    }
}
