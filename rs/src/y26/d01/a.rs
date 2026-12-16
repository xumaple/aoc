use super::*;

#[aoc_proc::aoc_run(26-01a)]
pub fn run(input: impl AsRef<str>) -> Result<IntType, BoxError> {
    let mut heap = input
        .as_ref()
        .lines()
        .map(IntType::ufrom)
        .counts()
        .into_iter()
        .map(|(k, v)| (v, k))
        .collect::<BinaryHeap<_>>();
    Ok(heap.pop().unwrap().1 * heap.pop().unwrap().1 * heap.pop().unwrap().1)
}
