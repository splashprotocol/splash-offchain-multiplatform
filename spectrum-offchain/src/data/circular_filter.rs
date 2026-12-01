use circular_buffer::FixedCircularBuffer;
use std::collections::HashSet;
use std::hash::Hash;

#[derive(Clone)]
pub struct CircularFilter<const N: usize, T> {
    buffer: FixedCircularBuffer<T, N>,
    filter: HashSet<T>,
}

impl<const N: usize, T> CircularFilter<N, T> {
    pub fn new() -> Self {
        Self {
            buffer: FixedCircularBuffer::new(),
            filter: HashSet::new(),
        }
    }

    pub fn one(x: T) -> Self
    where
        T: Copy + Hash + Eq,
    {
        Self {
            buffer: FixedCircularBuffer::from([x]),
            filter: HashSet::from([x]),
        }
    }
}

impl<const N: usize, T: Hash + Eq + Clone> CircularFilter<N, T> {
    /// Adds new element to filter.
    /// Returns evicted element if filter is full.
    pub fn add(&mut self, a: T) -> Option<T> {
        if self.filter.insert(a.clone()) {
            if let Err(a) = self.buffer.try_push_back(a) {
                if let Some(evicted_element) = self.buffer.pop_front() {
                    self.filter.remove(&evicted_element);
                    self.buffer.push_back(a);
                    return Some(evicted_element);
                }
            }
        }
        None
    }

    pub fn remove(&mut self, a: &T) -> bool {
        self.filter.remove(a)
    }

    pub fn back(&self) -> Option<&T> {
        self.buffer.back()
    }

    pub fn pop_back(&mut self) -> Option<T> {
        if let Some(x) = self.buffer.pop_back() {
            self.filter.remove(&x);
            return Some(x);
        }
        None
    }

    pub fn contains(&self, a: &T) -> bool {
        self.filter.contains(a)
    }
}

#[cfg(test)]
mod tests {
    use crate::data::circular_filter::CircularFilter;

    #[test]
    fn add_check_rotate() {
        let mut f = CircularFilter::<3, usize>::new();
        f.add(1);
        assert!(f.contains(&1));
        f.add(2);
        assert!(f.contains(&2));
        f.add(3);
        assert!(f.contains(&3));
        f.add(4);
        assert!(f.contains(&4));
        assert!(!f.contains(&1));
        assert!(f.contains(&2));
    }

    #[test]
    fn add_returns_the_evicted_front_element_when_full() {
        let mut f = CircularFilter::<2, u32>::new();
        assert_eq!(f.add(1), None);
        assert_eq!(f.add(2), None);
        // An element that is already in the filter changes nothing.
        assert_eq!(f.add(1), None);
        assert_eq!(f.add(3), Some(1));
        assert!(!f.contains(&1));
        assert_eq!(f.back(), Some(&3));
        assert_eq!(f.add(4), Some(2));
        assert!(f.contains(&3));
        assert!(f.contains(&4));
    }

    #[test]
    fn one_then_pop_back_empties_the_filter() {
        let mut f = CircularFilter::<3, u32>::one(7);
        assert!(f.contains(&7));
        assert_eq!(f.back(), Some(&7));
        assert_eq!(f.pop_back(), Some(7));
        assert!(!f.contains(&7));
        assert_eq!(f.pop_back(), None);
        assert_eq!(f.back(), None);
    }

    #[test]
    fn removed_element_keeps_its_buffer_slot_until_evicted() {
        let mut f = CircularFilter::<2, u32>::new();
        f.add(1);
        f.add(2);
        assert!(f.remove(&1));
        assert!(!f.remove(&1));
        assert!(!f.contains(&1));
        // `remove` touches the filter only, so 1 is still the front of the buffer.
        assert_eq!(f.add(3), Some(1));
        assert!(f.contains(&2));
        assert!(f.contains(&3));
    }

    #[test]
    fn clone_is_independent_of_the_original() {
        let mut a = CircularFilter::<2, u32>::new();
        a.add(1);
        let mut b = a.clone();
        b.add(2);
        assert_eq!(b.add(3), Some(1));
        assert!(a.contains(&1));
        assert!(!a.contains(&2));
        assert_eq!(a.back(), Some(&1));
    }
}
