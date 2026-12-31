//! Where the blocks of memory lie of a module whose instance lives for one run ([`OneRun`]): the arithmetic of the Letters module's allocator, whose
//! calls into the module's memory are in `src/abi.rs`, the only place where `unsafe` is allowed.
//!
//! **Why an allocator of our own.** VectorCraft counts a module's instructions and throws its instance away after the run. Rust's allocator for
//! WebAssembly keeps lists of free blocks to give memory back that nobody needs again, which took half of the instructions that a name has. Here
//! each block starts where the last one ended, and only the last one is ever given back or grown in place. A light plug-in's budget doesn't pay
//! for filling VectorCraft's 512 MiB, so the memory lasts.

use std::cell::Cell;

/// The bytes of a page of WebAssembly memory.
const PAGE: usize = 65_536;
/// The pages taken from the host beyond those needed, so that it is asked seldom.
const SPARE: usize = 15;

/// The address that new pages start at, where the module had `before` pages: what `memory.grow` answers, which is -1 when it gives none.
pub fn given(before: usize) -> Option<usize> {
    (before != usize::MAX).then_some(before).and_then(|before| before.checked_mul(PAGE))
}

/// Memory handed out from its start to its end, by addresses.
pub struct OneRun {
    /// Where the next block may start.
    at: Cell<usize>,
    /// Where the memory taken from the host ends.
    end: Cell<usize>,
}

impl OneRun {
    /// No memory yet.
    pub const fn new() -> OneRun {
        OneRun { at: Cell::new(0), end: Cell::new(0) }
    }

    /// The address of a new block of `size` bytes at a multiple of `align`. More memory comes from `grow`, which gives the address that so many new
    /// pages start at. `None` when it gives none, or when the block would end past what an address holds.
    pub fn take(&self, size: usize, align: usize, mut grow: impl FnMut(usize) -> Option<usize>) -> Option<usize> {
        if let Some(from) = self.fits(size, align)? {
            return Some(from);
        }
        let pages = size.checked_add(align)?.div_ceil(PAGE).checked_add(SPARE)?;
        let start = grow(pages)?;
        // Another part of the module may have taken memory in between, and what is left before it is given up.
        if start != self.end.get() {
            self.at.set(start);
        }
        self.end.set(start.checked_add(pages.checked_mul(PAGE)?)?);
        self.fits(size, align)?
    }

    /// The address of a new block in the memory there is, `None` inside when it doesn't fit, and outside when no address holds its end.
    fn fits(&self, size: usize, align: usize) -> Option<Option<usize>> {
        let from = self.at.get().checked_next_multiple_of(align)?;
        let to = from.checked_add(size)?;
        Some((to <= self.end.get()).then(|| {
            self.at.set(to);
            from
        }))
    }

    /// Takes the block of `size` bytes at `from` back, when it is the last one.
    pub fn give_back(&self, from: usize, size: usize) {
        if from + size == self.at.get() {
            self.at.set(from);
        }
    }

    /// Whether the block of `size` bytes at `from` is `wanted` bytes now, in its place: when it shrinks, or is the last one and the memory holds it.
    pub fn resize(&self, from: usize, size: usize, wanted: usize) -> bool {
        let last = from + size == self.at.get();
        let holds = from.checked_add(wanted).filter(|to| *to <= self.end.get());
        match holds.filter(|_| last) {
            Some(to) => {
                self.at.set(to);
                true
            }
            None => wanted <= size,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Memory that starts at `first`, and what was asked of the host.
    fn host(first: usize, asked: &mut Vec<usize>) -> impl FnMut(usize) -> Option<usize> {
        move |pages| {
            let start = first + asked.iter().sum::<usize>() * PAGE;
            asked.push(pages);
            Some(start)
        }
    }

    #[test]
    fn blocks_follow_one_another_and_the_host_is_asked_seldom() {
        let (memory, mut asked) = (OneRun::new(), Vec::new());
        let first = 3 * PAGE;
        {
            let mut grow = host(first, &mut asked);
            assert_eq!(memory.take(10, 1, &mut grow), Some(first));
            assert_eq!(memory.take(8, 8, &mut grow), Some(first + 16));
            // The 16 pages end with this block exactly, and the next one needs more.
            assert_eq!(memory.take(16 * PAGE - 24, 1, &mut grow), Some(first + 24));
            assert_eq!(memory.take(2 * PAGE, 16, &mut grow), Some(first + 16 * PAGE));
        }
        assert_eq!(asked, [16, 18]);
    }

    #[test]
    fn memory_that_does_not_follow_is_started_afresh() {
        let memory = OneRun::new();
        assert_eq!(memory.take(8, 8, |_| Some(PAGE)), Some(PAGE));
        assert_eq!(memory.take(17 * PAGE, 8, |_| Some(100 * PAGE)), Some(100 * PAGE));
    }

    #[test]
    fn the_host_answers_in_pages_and_with_all_ones_for_none() {
        assert_eq!([given(0), given(3), given(usize::MAX), given(usize::MAX / 2)], [Some(0), Some(3 * PAGE), None, None]);
    }

    #[test]
    fn without_memory_there_is_no_block() {
        let memory = OneRun::new();
        assert_eq!(memory.take(8, 8, |_| None), None);
        assert_eq!(memory.take(usize::MAX, 1, |_| Some(PAGE)), None);
        assert_eq!(memory.take(usize::MAX - PAGE, 8, |_| Some(PAGE)), None);
    }

    #[test]
    fn only_the_last_block_is_given_back_or_grows() {
        let memory = OneRun::new();
        let take = |size| memory.take(size, 1, |_| Some(PAGE)).unwrap();
        let (one, two) = (take(100), take(100));
        memory.give_back(one, 100);
        assert_eq!(take(1), two + 100, "the first block stays taken");
        memory.give_back(two + 100, 1);
        assert!(memory.resize(two, 100, 300) && !memory.resize(one, 100, 101) && memory.resize(one, 100, 50) && memory.resize(one, 100, 100));
        assert_eq!(take(1), two + 300);
        memory.give_back(two + 300, 1);
        // It shrinks in its place, and grows to the end of the memory and no further.
        assert!(memory.resize(two, 300, 20));
        assert_eq!(take(1), two + 20);
        memory.give_back(two + 20, 1);
        let left = 17 * PAGE - two;
        assert!(!memory.resize(two, 20, left + 1) && memory.resize(two, 20, left));
    }
}
