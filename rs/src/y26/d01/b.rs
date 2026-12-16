use super::*;
use std::cmp::Reverse;

#[aoc_proc::aoc_run(26-01b)]
pub fn run(input: impl AsRef<str>) -> Result<IntType, BoxError> {
    let mut heap = input
        .as_ref()
        .lines()
        .map(IntType::ufrom)
        .counts()
        .into_iter()
        .map(|(k, v)| Reverse((v, k)))
        .collect::<BinaryHeap<_>>();
    Ok(heap.pop().unwrap().0 .1 * heap.pop().unwrap().0 .1 * heap.pop().unwrap().0 .1)
}
