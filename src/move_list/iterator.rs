//! Iterators over generated move lists.

use super::{Move, MoveList};

impl MoveList {
    /// Returns an iterator that yields moves in order of decreasing value.
    #[inline]
    pub fn best_first_iter(&mut self) -> BestFirstMoveIterator<'_> {
        BestFirstMoveIterator::new(&mut self.moves)
    }
}

/// Lazy-sorting iterator that yields moves in order of decreasing evaluation value.
#[derive(Debug)]
pub struct BestFirstMoveIterator<'a> {
    moves: &'a mut [Move],
    current: usize,
}

impl<'a> BestFirstMoveIterator<'a> {
    #[inline]
    fn new(moves: &'a mut [Move]) -> Self {
        BestFirstMoveIterator { moves, current: 0 }
    }
}

impl Iterator for BestFirstMoveIterator<'_> {
    type Item = Move;

    #[inline]
    fn next(&mut self) -> Option<Self::Item> {
        let len = self.moves.len();
        if self.current >= len {
            return None;
        }

        let mut best_idx = self.current;
        let mut best_value = self.moves[best_idx].value;

        for (i, mv) in self.moves.iter().enumerate().skip(self.current + 1) {
            if mv.value > best_value {
                best_value = mv.value;
                best_idx = i;
            }
        }

        if best_idx != self.current {
            self.moves.swap(self.current, best_idx);
        }

        let mv = self.moves[self.current];
        self.current += 1;
        Some(mv)
    }

    #[inline]
    fn size_hint(&self) -> (usize, Option<usize>) {
        let remaining = self.moves.len() - self.current;
        (remaining, Some(remaining))
    }
}

impl ExactSizeIterator for BestFirstMoveIterator<'_> {}
