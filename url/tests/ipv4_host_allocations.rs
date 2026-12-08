//! Parsing an IPv4 host must not allocate: the parts fit on the stack.
//!
//! Regression test for a quadratic number of allocations in `parse_ipv4addr`
//! (one `Vec` for the split parts and one for the parsed numbers).

use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;
use std::net::Ipv4Addr;

use url::Host;

thread_local! {
    static ALLOCATIONS: Cell<usize> = const { Cell::new(0) };
}

struct CountingAllocator;

// SAFETY: every method forwards to `System`, which provides the actual
// allocator, and only counts calls made on this thread.
unsafe impl GlobalAlloc for CountingAllocator {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        ALLOCATIONS.with(|count| count.set(count.get() + 1));
        System.alloc(layout)
    }

    unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
        ALLOCATIONS.with(|count| count.set(count.get() + 1));
        System.alloc_zeroed(layout)
    }

    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        ALLOCATIONS.with(|count| count.set(count.get() + 1));
        System.realloc(ptr, layout, new_size)
    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        System.dealloc(ptr, layout)
    }
}

#[global_allocator]
static ALLOCATOR: CountingAllocator = CountingAllocator;

fn parse_without_allocating(input: &str) -> Host<String> {
    ALLOCATIONS.with(|count| count.set(0));
    let host = Host::parse(input).unwrap();
    assert_eq!(
        ALLOCATIONS.with(Cell::get),
        0,
        "parsing the IPv4 host {input:?} allocated"
    );
    host
}

#[test]
fn ipv4_hosts_parse_without_allocating() {
    assert_eq!(
        parse_without_allocating("192.168.0.1"),
        Host::<String>::Ipv4(Ipv4Addr::new(192, 168, 0, 1))
    );
    assert_eq!(
        parse_without_allocating("192.168.0.1."),
        Host::<String>::Ipv4(Ipv4Addr::new(192, 168, 0, 1))
    );
    assert_eq!(
        parse_without_allocating("0x7f.1"),
        Host::<String>::Ipv4(Ipv4Addr::new(127, 0, 0, 1))
    );
}
