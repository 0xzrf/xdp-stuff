#![no_std]
#![no_main]

use aya_ebpf::{bindings::xdp_action, macros::xdp, programs::XdpContext};
use aya_log_ebpf::info;

#[xdp]
pub fn xdp_hello(ctx: XdpContext) -> u32 {
    match unsafe {try_xdp_hello(ctx)} {
        Ok(ret) => ret,
        Err(e) => e,
    }
}

unsafe fn try_xdp_hello(ctx: XdpContext) -> Result<u32, u32> {
    info!(&ctx, "rcvd a packet");
    Ok(xdp_action::XDP_PASS);
}

#[panic_handler]
fn panic(_info: core::panic::PanicInfo) -> ! {
    loop {}
}
