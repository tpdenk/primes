use super::PrimeFinder;
use super::sieve::Sieve;

#[derive(Debug)]
pub struct NaiveSieve;

impl PrimeFinder for NaiveSieve {
    fn is_prime(&self, n: u128) -> bool {
        Sieve::is_prime_impl(n)
    }

    fn nth_prime(&self, n: usize) -> u128 {
        Sieve::nth_prime_impl(n, |p| p + p)
    }
}
