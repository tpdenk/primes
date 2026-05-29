mod legendre;
mod miller_rabin;
mod miller_rabin_magic;
mod naive;
mod naive_sieve;
mod naive_sqrt;
mod sieve;
mod sieve_erat;
mod sieve_erat_segmented;
mod sieve_erat_segmented_byte;
mod sieve_erat_segmented_byte_u64;
mod sieve_erat_segmented_u64;
mod sieve_erat_sqrt;
mod wheeled_sieve_erat;

pub use legendre::Legendre;
pub use miller_rabin::MillerRabin;
pub use miller_rabin_magic::MillerRabinMagic;
pub use naive::Naive;
pub use naive_sieve::NaiveSieve;
pub use naive_sqrt::NaiveSqrt;
pub use sieve_erat::SieveErat;
pub use sieve_erat_segmented::SieveEratSegmented;
pub use sieve_erat_segmented_byte::SieveEratSegmentedByte;
pub use sieve_erat_segmented_byte_u64::SieveEratSegmentedByteU64;
pub use sieve_erat_segmented_u64::SieveEratSegmentedU64;
pub use sieve_erat_sqrt::SieveEratSqrt;
pub use wheeled_sieve_erat::WheeledSieveErat;

pub trait PrimeFinder: Send + Sync + std::fmt::Debug + 'static {
    fn is_prime(&self, n: u128) -> bool;

    fn nth_prime(&self, n: usize) -> u128 {
        (0..).filter(|&x| self.is_prime(x)).nth(n).unwrap()
    }
}

pub fn all_implementations() -> Vec<Box<dyn PrimeFinder>> {
    vec![
        Box::new(Naive),
        Box::new(NaiveSqrt),
        Box::new(MillerRabin),
        Box::new(MillerRabinMagic),
        Box::new(NaiveSieve),
        Box::new(SieveErat),
        Box::new(SieveEratSqrt),
        Box::new(SieveEratSegmented),
        Box::new(SieveEratSegmentedByte),
        Box::new(SieveEratSegmentedU64),
        Box::new(SieveEratSegmentedByteU64),
        Box::new(WheeledSieveErat::<6>),
        Box::new(WheeledSieveErat::<7>),
        Box::new(WheeledSieveErat::<8>),
        Box::new(Legendre::<5>),
        Box::new(Legendre::<6>),
        Box::new(Legendre::<7>),
        Box::new(Legendre::<8>),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    pub const PRIMES: [u128; 200] = [
        2, 3, 5, 7, 11, 13, 17, 19, 23, 29, 31, 37, 41, 43, 47, 53, 59, 61, 67, 71, 73, 79, 83, 89,
        97, 101, 103, 107, 109, 113, 127, 131, 137, 139, 149, 151, 157, 163, 167, 173, 179, 181,
        191, 193, 197, 199, 211, 223, 227, 229, 233, 239, 241, 251, 257, 263, 269, 271, 277, 281,
        283, 293, 307, 311, 313, 317, 331, 337, 347, 349, 353, 359, 367, 373, 379, 383, 389, 397,
        401, 409, 419, 421, 431, 433, 439, 443, 449, 457, 461, 463, 467, 479, 487, 491, 499, 503,
        509, 521, 523, 541, 547, 557, 563, 569, 571, 577, 587, 593, 599, 601, 607, 613, 617, 619,
        631, 641, 643, 647, 653, 659, 661, 673, 677, 683, 691, 701, 709, 719, 727, 733, 739, 743,
        751, 757, 761, 769, 773, 787, 797, 809, 811, 821, 823, 827, 829, 839, 853, 857, 859, 863,
        877, 881, 883, 887, 907, 911, 919, 929, 937, 941, 947, 953, 967, 971, 977, 983, 991, 997,
        1009, 1013, 1019, 1021, 1031, 1033, 1039, 1049, 1051, 1061, 1063, 1069, 1087, 1091, 1093,
        1097, 1103, 1109, 1117, 1123, 1129, 1151, 1153, 1163, 1171, 1181, 1187, 1193, 1201, 1213,
        1217, 1223,
    ];

    fn test_is_prime(f: &dyn PrimeFinder) {
        for (i, &p) in PRIMES.iter().enumerate() {
            println!("Testing is_prime({p}) == true for {:?}", f);
            assert!(f.is_prime(p), "is_prime({p}) should be true");
            if i > 0 {
                let prev = PRIMES[i - 1];
                for n in prev + 1..p {
                    assert!(
                        !f.is_prime(n),
                        "is_prime({n}) should be false (between {prev} and {p})"
                    );
                }
            }
        }
    }

    fn test_nth_prime(f: &dyn PrimeFinder) {
        for (i, &p) in PRIMES.iter().enumerate() {
            println!("Testing nth_prime({i}) == {p} for {:?}", f);
            assert_eq!(
                f.nth_prime(i),
                p,
                "nth_prime({i}) should be {p} (got {})",
                f.nth_prime(i)
            );
        }
    }

    #[test]
    fn it_works() {
        for f in all_implementations() {
            test_is_prime(&*f);
            test_nth_prime(&*f);
        }
    }
}
