use crate::sbi::shutdown;
use core::panic::PanicInfo;

#[panic_handler]
fn panic(info: &PanicInfo) -> ! {
    if let Some(location) = info.location() {
        print!("Panicked at {}:{} ", location.file(), location.line());
    } else {
        print!("Panicked: ");
    }
    if let Some(msg) = info.message() {
        println!("{}", msg);
    } else {
        println!("(no message)");
    }
    shutdown()
}
