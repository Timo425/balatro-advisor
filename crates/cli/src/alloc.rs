//! The program's memory: the system's allocator, with the small blocks a thread frees kept for its next
//! ones. A simulated round asks for hundreds of small, short-lived ones (a hand's cards, a plan's
//! places): with the copying of memory, they took 15-23% of an analysis' time. Each thread
//! keeps its own, so none waits for another, and gives them back when it ends.

use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;

pub struct Kept;

/// Blocks are kept by their size, in steps of this many bytes (every block is aligned to it)
const STEP: usize = 16;
/// The sizes kept: up to `STEP * SIZES` bytes
const SIZES: usize = 64;
/// The most blocks a thread keeps of each size: up to 32 KB of it
const MOST: [usize; SIZES] = {
    let mut m = [0; SIZES];
    let mut k = 0;
    while k < SIZES {
        m[k] = (1 << 15) / ((k + 1) * STEP);
        k += 1;
    }
    m
};

/// The blocks of one size a thread keeps, each holding the address of the next
struct Pile {
    first: Cell<*mut u8>,
    count: Cell<usize>,
}

thread_local! {
    static PILES: [Pile; SIZES] = const { [const { Pile { first: Cell::new(std::ptr::null_mut()), count: Cell::new(0) } }; SIZES] };
    static END: End = const { End(Cell::new(false)) };
}

/// Gives a thread's blocks back when it ends; whether it has
struct End(Cell<bool>);

impl Drop for End {
    fn drop(&mut self) {
        PILES.with(|piles| {
            for (k, p) in piles.iter().enumerate() {
                // (full from here on: what's freed after this goes to the system)
                p.count.set(usize::MAX);
                let mut at = p.first.replace(std::ptr::null_mut());
                while !at.is_null() {
                    // SAFETY: a block of the pile holds the next one's address, and was the system's,
                    // of its size's layout
                    unsafe {
                        let next = at.cast::<*mut u8>().read();
                        System.dealloc(at, of_size(k));
                        at = next;
                    }
                }
            }
        });
    }
}

/// The pile a block of `l` is kept in, if any
#[inline(always)]
fn pile_of(l: &Layout) -> Option<usize> {
    let k = l.size().wrapping_sub(1) / STEP;
    (k < SIZES && l.align() <= STEP).then_some(k)
}

/// What a block of pile `k` was asked of the system as
#[inline(always)]
fn of_size(k: usize) -> Layout {
    // SAFETY: a power of two, and a size far below the most
    unsafe { Layout::from_size_align_unchecked((k + 1) * STEP, STEP) }
}

// SAFETY: every block comes from `System`; one of a pile's sizes is asked for, and given back, as that
// size (`of_size`), whichever layout it's handed out for, and is in one pile, or handed out, at a time
unsafe impl GlobalAlloc for Kept {
    #[inline]
    unsafe fn alloc(&self, l: Layout) -> *mut u8 {
        let Some(k) = pile_of(&l) else { return unsafe { System.alloc(l) } };
        PILES.with(|piles| {
            let p = &piles[k];
            let at = p.first.get();
            if at.is_null() {
                return unsafe { System.alloc(of_size(k)) };
            }
            p.first.set(unsafe { at.cast::<*mut u8>().read() });
            p.count.set(p.count.get() - 1);
            at
        })
    }

    #[inline]
    unsafe fn dealloc(&self, at: *mut u8, l: Layout) {
        let Some(k) = pile_of(&l) else { return unsafe { System.dealloc(at, l) } };
        PILES.with(|piles| {
            let p = &piles[k];
            let n = p.count.get();
            if n >= MOST[k] || n == 0 && END.try_with(|e| e.0.set(true)).is_err() {
                return unsafe { System.dealloc(at, of_size(k)) };
            }
            unsafe { at.cast::<*mut u8>().write(p.first.get()) };
            p.first.set(at);
            p.count.set(n + 1);
        })
    }

    #[inline]
    unsafe fn alloc_zeroed(&self, l: Layout) -> *mut u8 {
        if pile_of(&l).is_none() {
            return unsafe { System.alloc_zeroed(l) };
        }
        let at = unsafe { self.alloc(l) };
        if !at.is_null() {
            unsafe { at.write_bytes(0, l.size()) };
        }
        at
    }

    #[inline]
    unsafe fn realloc(&self, at: *mut u8, l: Layout, size: usize) -> *mut u8 {
        // SAFETY: the caller's: `size` is not 0 and doesn't overflow when rounded up to `l`'s alignment
        let to = unsafe { Layout::from_size_align_unchecked(size, l.align()) };
        match (pile_of(&l), pile_of(&to)) {
            (None, None) => unsafe { System.realloc(at, l, size) },
            (Some(a), Some(b)) if a == b => at,
            _ => unsafe {
                let new = self.alloc(to);
                if !new.is_null() {
                    std::ptr::copy_nonoverlapping(at, new, l.size().min(size));
                    self.dealloc(at, l);
                }
                new
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Blocks of every size and alignment, grown, shrunk and freed in any order on several threads, some
    /// on another than asked for them: aligned, theirs alone (what was written stays), zeroed where asked
    #[test]
    fn a_block_is_its_owners_alone_until_its_freed() {
        type Block = (usize, Layout, u8);
        let whole = |&(at, l, mark): &Block| unsafe { std::slice::from_raw_parts(at as *const u8, l.size()) }.iter().all(|&x| x == mark);
        let work = |seed: u64, handed: Vec<Block>| {
            let (mut x, mut held) = (seed, handed);
            for k in 0..60_000u32 {
                x = x.wrapping_mul(0x5851_f42d_4c95_7f2d).wrapping_add(0x1405_7b7e_f767_814f);
                let (pick, size, align, mark) = ((x >> 33) as usize, 1 + (x >> 40) as usize % 1200, 1 << ((x >> 52) % 6), k as u8);
                let l = Layout::from_size_align(size, align).unwrap();
                // SAFETY: each block is written within its size, and freed once, by the layout it has
                unsafe {
                    match pick % 5 {
                        0 | 1 if held.len() < 400 => {
                            let zeroed = pick % 2 == 0;
                            let at = if zeroed { Kept.alloc_zeroed(l) } else { Kept.alloc(l) };
                            assert!(!at.is_null() && (at as usize).is_multiple_of(align));
                            assert!(!zeroed || whole(&(at as usize, l, 0)));
                            at.write_bytes(mark, size);
                            held.push((at as usize, l, mark));
                        }
                        2 if !held.is_empty() => {
                            let n = pick / 5 % held.len();
                            let (at, was, old) = held[n];
                            let new = Kept.realloc(at as *mut u8, was, size);
                            let to = Layout::from_size_align(size, was.align()).unwrap();
                            assert!(!new.is_null() && (new as usize).is_multiple_of(was.align()) && whole(&(new as usize, Layout::from_size_align(size.min(was.size()), 1).unwrap(), old)));
                            new.write_bytes(mark, size);
                            held[n] = (new as usize, to, mark);
                        }
                        _ if !held.is_empty() => {
                            let b = held.swap_remove(pick / 5 % held.len());
                            assert!(whole(&b));
                            Kept.dealloc(b.0 as *mut u8, b.1);
                        }
                        _ => {}
                    }
                }
            }
            held
        };
        let mut left: Vec<Vec<Block>> = vec![vec![]; 4];
        for round in 0..4 {
            left = std::thread::scope(|s| left.drain(..).enumerate().map(|(k, held)| s.spawn(move || work(round * 4 + k as u64 + 1, held))).collect::<Vec<_>>().into_iter().map(|h| h.join().unwrap()).collect());
            // (each thread's blocks go on to the next one)
            left.rotate_left(1);
        }
        for b in left.concat() {
            assert!(whole(&b));
            unsafe { Kept.dealloc(b.0 as *mut u8, b.1) };
        }
    }
}
