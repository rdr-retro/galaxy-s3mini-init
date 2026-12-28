//! Asteroid-Rust wrapper v1.0 — Galaxy S3 mini (GT-I8190).
//! Discriminante tras bootloop v0.2-v0.9 (logo Samsung, LED rapido).
//! v0.9 probo que la cabecera original ya era golden exacta y que
//! cambiamos cmdline y truncamos trailer. v1.0 preserva todo eso y
//! este wrapper solo: LED lento + pantalla color 12 s, desmonta y
//! exec al init original renombrado /init.orig.
//! - LED lento/pantalla y luego Android CM: reempaquetado y nuestro
//!   binario ejecutan; el fallo estaba en la logica posterior v0.9.
//! - Bootloop igual sin LED lento: no se llega a ejecutar PID 1.
use std::ffi::CString;
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::time::Duration;

extern "C" {
    fn mount(src: *const std::os::raw::c_char, tgt: *const std::os::raw::c_char,
             fs: *const std::os::raw::c_char, flags: u32,
             data: *const std::os::raw::c_char) -> i32;
    fn umount2(tgt: *const std::os::raw::c_char, flags: i32) -> i32;
    fn mknod(path: *const std::os::raw::c_char, mode: u32, dev: u64) -> i32;
    fn execve(path: *const std::os::raw::c_char,
              argv: *const *const std::os::raw::c_char,
              envp: *const *const std::os::raw::c_char) -> i32;
    fn __errno_location() -> *mut i32;
}
fn c(s: &str) -> CString { CString::new(s).unwrap() }
fn errno() -> i32 { unsafe { *__errno_location() } }
fn log(msg: &str) {
    if let Ok(mut f) = OpenOptions::new().write(true).open("/dev/kmsg") {
        let _ = writeln!(f, "<6>asteroid-wrapper: {msg}");
    }
}
fn node(path: &str, major: u64, minor: u64) {
    if let Some(p) = std::path::Path::new(path).parent() { let _ = fs::create_dir_all(p); }
    let dev = (minor & 0xff) | (major << 8) | ((minor & !0xff) << 12);
    unsafe { mknod(c(path).as_ptr(), 0o20666, dev); }
}
fn do_mount(src: &str, tgt: &str, fstype: &str) {
    let _ = fs::create_dir_all(tgt);
    let rc = unsafe { mount(c(src).as_ptr(), c(tgt).as_ptr(), c(fstype).as_ptr(), 0, std::ptr::null()) };
    log(&format!("mount {tgt} rc={rc} errno={}", errno()));
}
fn led(on: bool) {
    for p in ["/sys/class/leds/button-backlight/brightness",
              "/sys/class/leds/touchkey/brightness",
              "/sys/class/sec/sec_touchkey/brightness"] {
        let _ = fs::write(p, if on { "255" } else { "0" });
    }
}
fn paint(on: bool) {
    // Color solido alterno 480x800: visible aunque el LED no exista.
    let px: [u8; 4] = if on { [0, 180, 60, 255] } else { [60, 30, 160, 255] };
    let buf: Vec<u8> = px.iter().cloned().cycle().take(480 * 800 * 4).collect();
    for p in ["/dev/graphics/fb0", "/dev/fb0"] {
        if let Ok(mut f) = OpenOptions::new().write(true).open(p) {
            let _ = f.write_all(&buf);
            break;
        }
    }
}
fn main() {
    node("/dev/kmsg", 1, 11);
    node("/dev/console", 5, 1);
    node("/dev/null", 1, 3);
    node("/dev/graphics/fb0", 29, 0);
    node("/dev/fb0", 29, 0);
    log("wrapper v1.0 ejecutado como PID 1");
    do_mount("proc", "/proc", "proc");
    do_mount("sysfs", "/sys", "sysfs");
    let _ = fs::write("/sys/class/graphics/fb0/blank", "0");
    for i in 0..12 {
        led(i % 2 == 0);
        paint(i % 2 == 0);
        std::thread::sleep(Duration::from_secs(1));
    }
    led(false);
    log("exec /init.orig como /init");
    unsafe {
        umount2(c("/sys").as_ptr(), 0);
        umount2(c("/proc").as_ptr(), 0);
        let path = c("/init.orig");
        let arg0 = c("/init");
        let argv = [arg0.as_ptr(), std::ptr::null()];
        let envp = [std::ptr::null()];
        execve(path.as_ptr(), argv.as_ptr(), envp.as_ptr());
    }
    // Si exec falla, quedarse vivo con LED lento: eso tambien es dato.
    log(&format!("exec fallo errno={}", errno()));
    let mut on = false;
    loop {
        on = !on;
        led(on);
        paint(on);
        std::thread::sleep(Duration::from_secs(1));
    }
}
