use super::PrimeFinder;

#[derive(Debug)]
pub struct Naive;

impl PrimeFinder for Naive {
    fn is_prime(&self, n: u128) -> bool {
        if n < 2 {
            return false;
        }
        (2..=n).all(|i| !n.is_multiple_of(i) || i == n)
    }
}
