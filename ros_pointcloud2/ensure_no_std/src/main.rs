#![no_std]
#![no_main]

use core::alloc::{GlobalAlloc, Layout};
use core::panic::PanicInfo;
use ros_pointcloud2::prelude::*;

/// The check is only built, never run, so it needs an allocator but never allocates.
struct NoAlloc;

unsafe impl GlobalAlloc for NoAlloc {
    unsafe fn alloc(&self, _layout: Layout) -> *mut u8 {
        core::ptr::null_mut()
    }

    unsafe fn dealloc(&self, _ptr: *mut u8, _layout: Layout) {}
}

#[global_allocator]
static ALLOCATOR: NoAlloc = NoAlloc;

/// The derive's expansion must compile without std.
#[derive(Clone, Copy, Debug, Default, PointConvertible)]
#[repr(C)]
struct PointXYZIT {
    x: f32,
    y: f32,
    z: f32,
    intensity: f32,
    t: u32,
}

#[panic_handler]
fn panic(_info: &PanicInfo) -> ! {
    loop {}
}

#[no_mangle]
pub extern "C" fn _start() -> ! {
    let _ = PointXYZIT::layout();
    loop {}
}
