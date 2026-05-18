use core::panic::PanicInfo;

#[panic_handler]
fn panic_handler(panic_info: &PanicInfo) -> ! {
    if let Some(location) = panic_info.location() {
        if let Some(msg) = panic_info.message() {
            println!("Panicked at {}:{}, {}", location.file(), location.line(), msg);
        } else {
            println!("Panicked at {}:{}, (no message)", location.file(), location.line());
        }
    } else {
        if let Some(msg) = panic_info.message() {
            println!("Panicked: {}", msg);
        } else {
            println!("Panicked: (no message)");
        }
    }
    loop {}
}
