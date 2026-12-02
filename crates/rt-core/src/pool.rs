//! The allocator of Wasm programs: small blocks come from free lists, one for each
//! size, instead of from the general allocator that Rust uses.
//!
//! A program makes and frees very many small things (objects, closures, strings),
//! and `dlmalloc`, the allocator that Rust puts in Wasm, spends about 11 ns on each
//! pair. A free list is a few instructions: freeing a block pushes it on the list of
//! its size, and the next block of that size is taken from there. JavaScript's
//! engine does about the same with its young objects, which is why it was faster.
//!
//! This is the one place in the library that needs `unsafe`: the `GlobalAlloc` trait
//! is `unsafe` to implement, because a mistake here breaks every other type. The code
//! is short, and `tests/pool.rs` calls it directly.
//!
//! Blocks of 256 bytes or less (and an alignment of 16 or less) are served here, the
//! rest by the system allocator as before. Memory is never given back to it:
//! Wasm memory never shrinks anyway. A freed block can be reused only for a block
//! of the same size class, so a program that frees many blocks of one size and then
//! asks for many of another uses more memory than it would with `dlmalloc`.
//!
//! What it costs: `dlmalloc` merges what is freed, so a tree of 130,000 objects that
//! is built again and again lands in memory in the order it was made; here it lands
//! in the order it was freed, and is 20 to 30% slower to walk (`buildTrees`). Code
//! that frees as it goes (strings, vectors, short-lived objects) is up to twice as
//! fast. Keeping the free addresses in a stack of their own, away from the blocks,
//! made `buildTrees` 10% faster but used 15% more memory, so it was not done.

use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::UnsafeCell;

/// Sizes 16, 32, ... 256.
const CLASSES: usize = 16;
const STEP: usize = 16;
const LARGEST: usize = CLASSES * STEP;
/// How much is taken from the system at a time, to cut into blocks.
const CHUNK: usize = 1 << 16;

struct State {
    /// The first free block of each size, or null. A free block holds the address
    /// of the next one in its first bytes.
    free: [*mut u8; CLASSES],
    /// The part of the latest chunk that has not been cut yet.
    next: *mut u8,
    end: *mut u8,
}

pub struct Pool(UnsafeCell<State>);

// Wasm programs have one thread, so nothing else can use the state at the same
// time. (The tests use one thread too.)
unsafe impl Sync for Pool {}

impl Default for Pool {
    fn default() -> Pool {
        Pool::new()
    }
}

/// Does this block come from the pool? The answer depends only on the layout, so
/// freeing finds the same place as making.
fn pooled(layout: &Layout) -> bool {
    layout.size() != 0 && layout.size() <= LARGEST && layout.align() <= STEP
}

impl Pool {
    pub const fn new() -> Pool {
        Pool(UnsafeCell::new(State {
            free: [std::ptr::null_mut(); CLASSES],
            next: std::ptr::null_mut(),
            end: std::ptr::null_mut(),
        }))
    }
}

unsafe impl GlobalAlloc for Pool {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        if !pooled(&layout) {
            // SAFETY: the caller keeps the contract of `GlobalAlloc::alloc`.
            return unsafe { System.alloc(layout) };
        }
        let class = (layout.size() - 1) / STEP;
        // SAFETY: one thread, and no reference to the state outlives this call.
        let state = unsafe { &mut *self.0.get() };
        let head = state.free[class];
        if !head.is_null() {
            // SAFETY: a free block holds the address of the next one, written by
            // `dealloc` below, and is at least 16 bytes long and aligned.
            state.free[class] = unsafe { *(head as *mut *mut u8) };
            return head;
        }
        let size = (class + 1) * STEP;
        if (state.end as usize) - (state.next as usize) < size {
            // SAFETY: a valid layout of non-zero size.
            let chunk = unsafe { System.alloc(Layout::from_size_align_unchecked(CHUNK, STEP)) };
            if chunk.is_null() {
                return chunk;
            }
            state.next = chunk;
            // SAFETY: the chunk is `CHUNK` bytes long.
            state.end = unsafe { chunk.add(CHUNK) };
        }
        let block = state.next;
        // SAFETY: there are at least `size` bytes left in the chunk.
        state.next = unsafe { block.add(size) };
        block
    }

    unsafe fn dealloc(&self, block: *mut u8, layout: Layout) {
        if !pooled(&layout) {
            // SAFETY: made by `System.alloc` above, with this layout.
            return unsafe { System.dealloc(block, layout) };
        }
        let class = (layout.size() - 1) / STEP;
        // SAFETY: one thread, as in `alloc`.
        let state = unsafe { &mut *self.0.get() };
        // SAFETY: the block is at least 16 bytes long and aligned, and is no longer
        // used by its owner.
        unsafe { *(block as *mut *mut u8) = state.free[class] };
        state.free[class] = block;
    }
}

#[cfg(target_arch = "wasm32")]
#[global_allocator]
static POOL: Pool = Pool::new();
