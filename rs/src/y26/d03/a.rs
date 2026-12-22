use super::*;

#[aoc_proc::aoc_run(26-03a)]
pub fn run(input: impl AsRef<str>) -> Result<IntType, BoxError> {
    Ok(input.as_ref().parse::<Forest>()?.count_squares())
}
