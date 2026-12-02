//! The pool allocator, used directly (a test cannot replace the global one).

use crate::*;
use std::alloc::{GlobalAlloc, Layout};

fn layout(size: usize, align: usize) -> Layout {
    Layout::from_size_align(size, align).unwrap()
}

#[test]
fn a_freed_block_is_used_again() {
    let pool = Pool::new();
    let layout = layout(32, 8);
    unsafe {
        let first = pool.alloc(layout);
        pool.dealloc(first, layout);
        assert_eq!(pool.alloc(layout), first);
    }
}

#[test]
fn blocks_of_every_small_size_stay_apart_and_keep_their_bytes() {
    let pool = Pool::new();
    let mut blocks = Vec::new();
    unsafe {
        for size in 1..=300usize {
            let layout = layout(size, 1);
            let block = pool.alloc(layout);
            assert!(!block.is_null());
            std::ptr::write_bytes(block, size as u8, size);
            blocks.push((block, layout));
        }
        for &(block, layout) in &blocks {
            let bytes = std::slice::from_raw_parts(block, layout.size());
            assert!(
                bytes.iter().all(|&b| b == layout.size() as u8),
                "{}",
                layout.size()
            );
        }
        for (block, layout) in blocks {
            pool.dealloc(block, layout);
        }
    }
}

#[test]
fn small_blocks_are_aligned() {
    let pool = Pool::new();
    unsafe {
        for align in [1, 2, 4, 8, 16] {
            let layout = layout(24, align);
            let block = pool.alloc(layout);
            assert_eq!(block as usize % align, 0);
            pool.dealloc(block, layout);
        }
    }
}

#[test]
fn big_and_over_aligned_blocks_work() {
    let pool = Pool::new();
    unsafe {
        for layout in [layout(100_000, 8), layout(64, 64), layout(16, 256)] {
            let block = pool.alloc(layout);
            assert!(!block.is_null());
            assert_eq!(block as usize % layout.align(), 0);
            std::ptr::write_bytes(block, 7, layout.size());
            pool.dealloc(block, layout);
        }
    }
}

#[test]
fn growing_a_block_keeps_what_it_held() {
    let pool = Pool::new();
    unsafe {
        let mut layout = layout(16, 1);
        let mut block = pool.alloc(layout);
        std::ptr::write_bytes(block, 9, 16);
        // Across the sizes where a block moves from the pool to the system.
        for new_size in [20, 100, 256, 257, 1000] {
            block = pool.realloc(block, layout, new_size);
            let kept = layout.size().min(16);
            assert!(
                std::slice::from_raw_parts(block, kept)
                    .iter()
                    .all(|&b| b == 9)
            );
            layout = self::layout(new_size, 1);
        }
        pool.dealloc(block, layout);
    }
}

#[test]
fn many_blocks_can_be_made_and_freed_in_any_order() {
    let pool = Pool::new();
    unsafe {
        let layout = layout(48, 8);
        let blocks: Vec<*mut u8> = (0..10_000).map(|_| pool.alloc(layout)).collect();
        let mut sorted = blocks.clone();
        sorted.sort();
        sorted.dedup();
        assert_eq!(sorted.len(), blocks.len(), "two blocks were the same");
        for &block in blocks.iter().rev().step_by(2) {
            pool.dealloc(block, layout);
        }
        for &block in blocks.iter().rev().skip(1).step_by(2) {
            pool.dealloc(block, layout);
        }
        // Everything freed is there to be used again: no new memory is needed.
        let again: Vec<*mut u8> = (0..10_000).map(|_| pool.alloc(layout)).collect();
        let mut after = again.clone();
        after.sort();
        assert_eq!(after, sorted);
    }
}
