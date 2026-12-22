use super::*;

#[aoc_proc::aoc_run(26-05b)]
pub fn run(input: impl AsRef<str>) -> Result<IntType, BoxError> {
    let microwave = input.as_ref().parse::<Microwave>()?;
    let mut reachable = HashSet::new();
    let mut current = HashSet::from([0]);
    while !current.is_empty() {
        current = current
            .into_iter()
            .flat_map(|n| microwave.0.iter().map(move |button| button.apply_on(n)))
            .filter(|n| reachable.insert(*n))
            .collect();
    }
    Ok(reachable.into_iter().sum())
}
