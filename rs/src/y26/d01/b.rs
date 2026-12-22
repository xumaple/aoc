use super::*;
use std::cmp::Reverse;

#[aoc_proc::aoc_run(26-01b)]
pub fn run(input: impl AsRef<str>) -> Result<IntType, BoxError> {
    let product = input
        .as_ref()
        .lines()
        .map(IntType::ufrom)
        .counts()
        .into_iter()
        .map(|(k, v)| Reverse((v, k)))
        .into_sorted_iter()
        .map(|Reverse((_, v))| v)
        .take(3)
        .product();
    Ok(product)
}
