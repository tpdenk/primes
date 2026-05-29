use super::PrimeFinder;

#[derive(Debug)]
pub struct NaiveSqrt;

impl PrimeFinder for NaiveSqrt {
    fn is_prime(&self, n: u128) -> bool {
        if n < 2 {
            return false;
        }
        (2..=n.isqrt()).all(|i| !n.is_multiple_of(i))
    }
}
