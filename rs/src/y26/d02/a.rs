use super::*;

#[aoc_proc::aoc_run(26-02a)]
pub fn run(input: impl AsRef<str>) -> Result<IntType, BoxError> {
    let sum = input
        .as_ref()
        .chars()
        .map(WayPoint::ufrom)
        .fold((WayPoint::Red, 0), |(prev, sum), next| {
            (next, sum + prev.distance_to(&next))
        })
        .1;
    Ok(sum)
}
