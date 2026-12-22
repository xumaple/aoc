use super::*;

#[aoc_proc::aoc_run(26-02b)]
pub fn run(input: impl AsRef<str>) -> Result<IntType, BoxError> {
    let sum = input
        .as_ref()
        .chars()
        .map(WayPoint::ufrom)
        .counts()
        .iter()
        .into_sorted_iter()
        .fold(
            (WayPoint::Red, 0),
            |(prev, sum), (next, count)| match *next {
                WayPoint::Red => (*next, sum + (WayPoint::COUNT * *count) as IntType),
                _ => (
                    *next,
                    sum + prev.distance_to(next) + (WayPoint::COUNT * (*count - 1)) as IntType,
                ),
            },
        )
        .1;
    Ok(sum)
}
