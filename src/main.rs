#![no_std]
#![no_main]

mod vga_buffers;

use core::panic::PanicInfo;

#[panic_handler]
fn panic(_info: &PanicInfo) -> ! {
    loop {}
}

static HELLO: &[u8] = b"Hello, World!";
#[unsafe(no_mangle)]
pub extern "C" fn _start() -> ! {
    vga_buffers::print_something();

    loop {

    }
}

//cargo bootimage
//qemu-system-x86_64 -drive format=raw,file=target/x86_64-unknown-none/debug/bootimage-os_kernel.bin