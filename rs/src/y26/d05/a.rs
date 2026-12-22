use super::*;

#[aoc_proc::aoc_run(26-05a)]
pub fn run(input: impl AsRef<str>) -> Result<IntType, BoxError> {
    let microwave = input.as_ref().parse::<Microwave>()?;
    Ok((0..3)
        .fold(HashSet::from([0]), |set: HashSet<IntType>, _| {
            set.into_iter()
                .flat_map(|n| microwave.0.iter().map(move |button| button.apply_on(n)))
                .collect()
        })
        .into_iter()
        .sum())
}
