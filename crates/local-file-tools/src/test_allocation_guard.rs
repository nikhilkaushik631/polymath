//! Test-process allocation guard for hostile parser fixtures only.
//!
//! macOS rejects RLIMIT_DATA/RLIMIT_AS on this machine. This allocator rejects
//! each request above 64 MiB before delegating to System. Total RSS is separately
//! watched by the parent child-process harness; this is not a total heap limit.
//! All unsafe code is confined to this cfg(test) System delegation. Production
//! library builds do not include this module or replace their allocator.
use std::alloc::{GlobalAlloc, Layout, System};
const MAX_ALLOCATION: usize = 64 * 1024 * 1024;
struct Capped;
#[global_allocator]
static TEST_ALLOCATOR: Capped = Capped;
// SAFETY: permitted operations forward their exact layout/pointer arguments to
// System. Oversized alloc/realloc returns null, preserving realloc's old block.
unsafe impl GlobalAlloc for Capped {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        if layout.size() > MAX_ALLOCATION {
            std::ptr::null_mut()
        } else {
            // SAFETY: caller provides the valid GlobalAlloc layout.
            unsafe { System.alloc(layout) }
        }
    }
    unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
        if layout.size() > MAX_ALLOCATION {
            std::ptr::null_mut()
        } else {
            // SAFETY: same layout contract, with System supplying zeroed bytes.
            unsafe { System.alloc_zeroed(layout) }
        }
    }
    unsafe fn realloc(&self, pointer: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        if new_size > MAX_ALLOCATION {
            std::ptr::null_mut()
        } else {
            // SAFETY: caller guarantees pointer/layout/new_size validity; the
            // original allocator was System through this delegating guard.
            unsafe { System.realloc(pointer, layout, new_size) }
        }
    }
    unsafe fn dealloc(&self, pointer: *mut u8, layout: Layout) {
        // SAFETY: every non-null allocation came from System with this layout.
        unsafe { System.dealloc(pointer, layout) }
    }
}
#[test]
fn oversized_requests_are_rejected_without_system_allocation() {
    let layout = Layout::from_size_align(MAX_ALLOCATION + 1, 8).unwrap();
    // SAFETY: valid layouts; guard returns null without allocating. The hostile
    // parser tests must still return proper errors, not allocation aborts.
    assert!(unsafe { TEST_ALLOCATOR.alloc(layout) }.is_null());
    assert!(unsafe { TEST_ALLOCATOR.alloc_zeroed(layout) }.is_null());
}
