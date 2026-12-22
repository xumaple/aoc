use std::collections::BinaryHeap;

pub struct SortedIter<T> {
    heap: BinaryHeap<T>,
}

impl<T: Ord> Iterator for SortedIter<T> {
    type Item = T;

    fn next(&mut self) -> Option<Self::Item> {
        self.heap.pop()
    }
}

pub trait IntoSortedIter<T> {
    fn into_sorted_iter(self) -> SortedIter<T>;
}

impl<T, I> IntoSortedIter<T> for I
where
    I: Iterator<Item = T>,
    T: Ord,
{
    fn into_sorted_iter(self) -> SortedIter<T> {
        SortedIter {
            heap: self.collect(),
        }
    }
}
