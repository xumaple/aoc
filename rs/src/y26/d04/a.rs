use super::*;

#[aoc_proc::aoc_run(26-04a)]
pub fn run(input: impl AsRef<str>) -> Result<IntType, BoxError> {
    let sum = input
        .as_ref()
        .lines()
        .map(|line| BarCode::from(line.chars()).shortest_possible_sequence())
        .sum();
    Ok(sum)
}
