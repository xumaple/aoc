use super::*;

#[aoc_proc::aoc_run(26-04b)]
pub fn run(input: impl AsRef<str>) -> Result<IntType, BoxError> {
    let barcode = BarCode(
        input
            .as_ref()
            .chars()
            .filter(|c| *c != '\n')
            .map(Color::ufrom)
            .collect(),
    );
    Ok(barcode.shortest_possible_sequence())
}
