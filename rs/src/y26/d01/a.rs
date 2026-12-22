use super::*;

#[aoc_proc::aoc_run(26-01a)]
pub fn run(input: impl AsRef<str>) -> Result<IntType, BoxError> {
    let product = input
        .as_ref()
        .lines()
        .map(IntType::ufrom)
        .counts()
        .into_iter()
        .map(|(k, v)| (v, k))
        .into_sorted_iter()
        .take(3)
        .map(|(_, v)| v)
        .product();
    Ok(product)
}
