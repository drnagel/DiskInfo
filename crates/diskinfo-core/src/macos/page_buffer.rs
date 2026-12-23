//! A zeroed buffer that shares its memory pages with nothing else.
//!
//! The NVMe SMART user client gets the address of the caller's buffer and the kernel fills
//! it in directly. With a small heap buffer, other data in the same memory page was
//! corrupted whenever another thread wrote to it during the request: random crashes inside
//! the allocator, seen in about a third of the runs of a four-thread stress test. The
//! kernel apparently writes back the whole page, not only the bytes that were asked for.
//! Buffers made of whole pages ended the crashes.
//!
//! A lock around the requests is no substitute, because every thread of the process
//! allocates memory, including the app's user interface.

use std::alloc::{alloc_zeroed, dealloc, handle_alloc_error, Layout};
use std::ptr::NonNull;

/// Page size of Apple Silicon, and a multiple of the 4 KiB pages of Intel Macs.
const PAGE_SIZE: usize = 16 * 1024;

pub struct PageBuffer {
    ptr: NonNull<u8>,
    len: usize,
    layout: Layout,
}

impl PageBuffer {
    pub fn new(len: usize) -> Self {
        // At least one page, because zero-sized allocations are not allowed.
        let size = len.max(1).next_multiple_of(PAGE_SIZE);
        let layout = Layout::from_size_align(size, PAGE_SIZE).expect("valid buffer size");
        // SAFETY: the layout has a non-zero size.
        let ptr = NonNull::new(unsafe { alloc_zeroed(layout) })
            .unwrap_or_else(|| handle_alloc_error(layout));
        PageBuffer { ptr, len, layout }
    }

    pub fn as_mut_ptr(&mut self) -> *mut u8 {
        self.ptr.as_ptr()
    }

    pub fn to_vec(&self) -> Vec<u8> {
        // SAFETY: `len` bytes were allocated and zeroed in `new`.
        unsafe { std::slice::from_raw_parts(self.ptr.as_ptr(), self.len) }.to_vec()
    }
}

impl Drop for PageBuffer {
    fn drop(&mut self) {
        // SAFETY: allocated in `new` with this same layout.
        unsafe { dealloc(self.ptr.as_ptr(), self.layout) }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn owns_whole_zeroed_pages() {
        for len in [0, 1, 512, 4096, PAGE_SIZE + 1] {
            let mut buf = PageBuffer::new(len);
            assert_eq!(buf.as_mut_ptr() as usize % PAGE_SIZE, 0);
            assert_eq!(buf.layout.size() % PAGE_SIZE, 0);
            assert!(buf.layout.size() >= len);
            assert_eq!(buf.to_vec(), vec![0; len]);
        }
    }
}
