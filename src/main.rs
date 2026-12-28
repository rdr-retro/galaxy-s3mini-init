//! Asteroid-Rust init minimo v0.9 — Galaxy S3 mini (GT-I8190).
//! Diagnostico discriminante tras bootloop v0.2-v0.7 (solo logo
//! Samsung y reinicio, sin stage log).
//!
//! Lo que la evidencia ya descarta: bootpatch es el mismo tipo de
//! binario (musl armv7 hard-float estatico) y SI ejecuto en TWRP
//! (el install.log se escribe despues de verify-elf-arm), asi que
//! no es el formato ELF ni la ABI float.
//!
//! Variables que v0.8 elimina frente a v0.7:
//! - Sin hilos: el watchdog se alimenta en el bucle principal
//!   (v0.7 abria el watchdog antes de pintar y lo alimentaba un
//!   hilo; si el hilo no arrancaba o no alimentaba, reinicio).
//! - Sin mounts de storage al principio, sin SELinux, sin tactil,
//!   sin inventario: primero pintar ETAPA y quedarse vivo.
//! - Contador de segundos en pantalla: una foto dice cuanto
//!   vivio antes de reiniciar (discrimina watchdog vs panic).
//! - Soft-float (musleabi) por si acaso, aunque bootpatch hf va.
//! PID 1 nunca sale: si algo panica, se repinta y se sigue.
use std::ffi::CString;
use std::fs::{self, File, OpenOptions};
use std::io::{Seek, SeekFrom, Write};
use std::os::unix::fs::OpenOptionsExt;
use std::os::unix::io::AsRawFd;
use std::time::{Duration, Instant};

pub const VERSION: &str = "v0.9 GOLDEN";
const SCREEN_W: u32 = 480;
const SCREEN_H: u32 = 800;

extern "C" {
    fn mount(src: *const std::os::raw::c_char, tgt: *const std::os::raw::c_char, fs: *const std::os::raw::c_char, flags: u32, data: *const std::os::raw::c_char) -> i32;
    fn mknod(path: *const std::os::raw::c_char, mode: u32, dev: u64) -> i32;
    fn open(path: *const std::os::raw::c_char, flags: i32, ...) -> i32;
    fn dup2(oldfd: i32, newfd: i32) -> i32;
    fn close(fd: i32) -> i32;
    fn signal(signum: i32, handler: usize) -> usize;
    fn ioctl(fd: i32, request: u32, ...) -> i32;
    fn fork() -> i32;
    fn waitpid(pid: i32, status: *mut i32, options: i32) -> i32;
    fn kill(pid: i32, sig: i32) -> i32;
    fn _exit(status: i32) -> !;
    fn __errno_location() -> *mut i32;
}
fn c(s: &str) -> CString { CString::new(s).unwrap() }
fn errno() -> i32 { unsafe { *__errno_location() } }
fn read(p: &str) -> String { fs::read_to_string(p).unwrap_or_default().trim().to_string() }

fn log(msg: &str) {
    if let Ok(mut f) = OpenOptions::new().write(true).open("/dev/kmsg") {
        let _ = writeln!(f, "<6>asteroid-init: {msg}");
    }
    for dir in ["/external_sd", "/cache"] {
        if let Ok(mut f) = OpenOptions::new().create(true).append(true)
            .open(format!("{dir}/asteroid-stage.log")) {
            let _ = writeln!(f, "{msg}");
        }
    }
}
fn node(path: &str, major: u64, minor: u64) {
    if let Some(p) = std::path::Path::new(path).parent() { let _ = fs::create_dir_all(p); }
    let dev = (minor & 0xff) | (major << 8) | ((minor & !0xff) << 12);
    unsafe { mknod(c(path).as_ptr(), 0o20666, dev); }
}
fn do_mount(src: &str, tgt: &str, fstype: &str) -> bool {
    let _ = fs::create_dir_all(tgt);
    let rc = unsafe { mount(c(src).as_ptr(), c(tgt).as_ptr(), c(fstype).as_ptr(), 0, std::ptr::null()) };
    if rc != 0 { log(&format!("mount {tgt} fallo errno {}", errno())); false }
    else { log(&format!("mount {tgt} ok")); true }
}
fn mount_bounded(src: &str, tgt: &str, fstype: &str, secs: u64) -> bool {
    let _ = fs::create_dir_all(tgt);
    let (cs, ct, cf) = (c(src), c(tgt), c(fstype));
    let pid = unsafe { fork() };
    if pid == 0 {
        let rc = unsafe { mount(cs.as_ptr(), ct.as_ptr(), cf.as_ptr(), 0, std::ptr::null()) };
        unsafe { _exit(if rc == 0 { 0 } else { errno().clamp(1, 200) }) }
    }
    if pid < 0 { return false; }
    let deadline = Instant::now() + Duration::from_secs(secs);
    loop {
        let mut status: i32 = 0;
        if unsafe { waitpid(pid, &mut status, 1) } == pid {
            let code = (status >> 8) & 0xff;
            log(&format!("mount {src} en {tgt} codigo {code}"));
            return code == 0;
        }
        if Instant::now() >= deadline {
            log(&format!("mount {src} en {tgt} TIMEOUT"));
            unsafe { kill(pid, 9); let mut st: i32 = 0; waitpid(pid, &mut st, 0); }
            return false;
        }
        std::thread::sleep(Duration::from_millis(50));
    }
}

// fuente 5x7 minima
fn glyph(ch: char) -> [u8; 7] {
    match ch {
        'A' => [0x0E,0x11,0x11,0x1F,0x11,0x11,0x11],
        'C' => [0x0E,0x11,0x10,0x10,0x10,0x11,0x0E],
        'D' => [0x1C,0x12,0x11,0x11,0x11,0x12,0x1C],
        'E' => [0x1F,0x10,0x10,0x1E,0x10,0x10,0x1F],
        'G' => [0x0E,0x11,0x10,0x17,0x11,0x11,0x0F],
        'I' => [0x0E,0x04,0x04,0x04,0x04,0x04,0x0E],
        'L' => [0x10,0x10,0x10,0x10,0x10,0x10,0x1F],
        'M' => [0x11,0x1B,0x15,0x15,0x11,0x11,0x11],
        'N' => [0x11,0x19,0x15,0x13,0x11,0x11,0x11],
        'O' => [0x0E,0x11,0x11,0x11,0x11,0x11,0x0E],
        'P' => [0x1E,0x11,0x11,0x1E,0x10,0x10,0x10],
        'R' => [0x1E,0x11,0x11,0x1E,0x14,0x12,0x11],
        'S' => [0x0F,0x10,0x10,0x0E,0x01,0x01,0x1E],
        'T' => [0x1F,0x04,0x04,0x04,0x04,0x04,0x04],
        'V' => [0x11,0x11,0x11,0x11,0x11,0x0A,0x04],
        '0' => [0x0E,0x11,0x13,0x15,0x19,0x11,0x0E],
        '1' => [0x04,0x0C,0x04,0x04,0x04,0x04,0x0E],
        '2' => [0x0E,0x11,0x01,0x02,0x04,0x08,0x1F],
        '3' => [0x1F,0x02,0x04,0x02,0x01,0x11,0x0E],
        '4' => [0x02,0x06,0x0A,0x12,0x1F,0x02,0x02],
        '5' => [0x1F,0x10,0x1E,0x01,0x01,0x11,0x0E],
        '6' => [0x06,0x08,0x10,0x1E,0x11,0x11,0x0E],
        '7' => [0x1F,0x01,0x02,0x04,0x04,0x04,0x04],
        '8' => [0x0E,0x11,0x11,0x0E,0x11,0x11,0x0E],
        '9' => [0x0E,0x11,0x11,0x0F,0x01,0x11,0x0E],
        '.' => [0,0,0,0,0,0x0C,0x0C],
        _ => [0; 7],
    }
}

struct Fb { f: File, w: u32, h: u32, stride: u32, bpp: u32 }
impl Fb {
    fn open() -> Option<Fb> {
        let vs = read("/sys/class/graphics/fb0/virtual_size");
        let mut it = vs.split(',').filter_map(|x| x.trim().parse::<u32>().ok());
        let w = it.next().unwrap_or(SCREEN_W).clamp(1, SCREEN_W);
        let h = it.next().unwrap_or(SCREEN_H).clamp(1, SCREEN_H);
        let bpp: u32 = read("/sys/class/graphics/fb0/bits_per_pixel").parse().unwrap_or(32).clamp(16, 32);
        let min_stride = w * bpp / 8;
        let stride: u32 = read("/sys/class/graphics/fb0/stride").parse().unwrap_or(min_stride)
            .clamp(min_stride, min_stride * 2);
        if (stride as u64) * (h as u64) > 32 * 1024 * 1024 { return None; }
        let f = OpenOptions::new().read(true).write(true).open("/dev/graphics/fb0")
            .or_else(|_| OpenOptions::new().read(true).write(true).open("/dev/fb0")).ok()?;
        unsafe { ioctl(f.as_raw_fd(), 0x4611, 0usize) }; // FBIOBLANK unblank
        Some(Fb { f, w, h, stride, bpp })
    }
    fn draw(&mut self, etapa: u32, secs: u64, extra: &str) {
        let bytes = (self.bpp / 8).max(2);
        let mut buf = vec![0u8; (self.stride * self.h) as usize];
        let (w, h, stride) = (self.w, self.h, self.stride);
        let put = |buf: &mut [u8], x: u32, y: u32, r: u8, g: u8, b: u8| {
            if x >= w || y >= h { return; }
            let o = (y * stride + x * bytes) as usize;
            if o + 4 <= buf.len() {
                if bytes >= 4 { buf[o]=b; buf[o+1]=g; buf[o+2]=r; buf[o+3]=255; }
                else { let v: u16 = (((r as u16)>>3)<<11)|(((g as u16)>>2)<<5)|((b as u16)>>3);
                       buf[o]=v as u8; buf[o+1]=(v>>8) as u8; }
            }
        };
        for y in 0..h { for x in 0..w { put(&mut buf, x, y, 4, 10, 30); } }
        let text = |buf: &mut [u8], s: &str, y0: u32, sc: u32, r: u8, g: u8, b: u8| {
            let tw = s.len() as u32 * 6 * sc;
            let mut x0 = w.saturating_sub(tw) / 2;
            for ch in s.chars() {
                let gl = glyph(ch.to_ascii_uppercase());
                for (row, bits) in gl.iter().enumerate() {
                    for col in 0..5 {
                        if bits & (0x10 >> col) != 0 {
                            for dy in 0..sc { for dx in 0..sc {
                                put(buf, x0 + col*sc + dx, y0 + row as u32*sc + dy, r, g, b);
                            }}
                        }
                    }
                }
                x0 += 6 * sc;
            }
        };
        text(&mut buf, "ASTEROID", h/4, 6, 255, 255, 255);
        text(&mut buf, VERSION, h/4 + 70, 4, 160, 200, 255);
        text(&mut buf, &format!("ETAPA {etapa}"), h/2, 8, 255, 220, 60);
        text(&mut buf, &format!("VIVO {secs}S"), h/2 + 110, 6, 160, 255, 190);
        text(&mut buf, extra, h/2 + 200, 3, 200, 200, 200);
        let _ = self.f.seek(SeekFrom::Start(0));
        let _ = self.f.write_all(&buf);
    }
}

fn run() {
    let t0 = Instant::now();
    // Nodos minimos antes que nada (sin devtmpfs encima de /dev).
    node("/dev/console", 5, 1);
    node("/dev/null", 1, 3);
    node("/dev/kmsg", 1, 11);
    node("/dev/watchdog", 10, 130);
    node("/dev/graphics/fb0", 29, 0);
    node("/dev/fb0", 29, 0);
    unsafe {
        signal(13, 1); // SIGPIPE ignore
        for path in ["/dev/console", "/dev/null"] {
            let fd = open(c(path).as_ptr(), 0o2);
            if fd >= 0 { dup2(fd, 0); dup2(fd, 1); dup2(fd, 2); if fd > 2 { close(fd); } break; }
        }
    }
    // Pintar ANTES de cualquier mount: si esto se ve, PID 1 ejecuto.
    let mut fb = Fb::open();
    if let Some(f) = fb.as_mut() { f.draw(1, 0, "PID1 VIVO"); }
    log("etapa 1: init ejecutado, nodos minimos, primer pintado");
    do_mount("proc", "/proc", "proc");
    do_mount("sysfs", "/sys", "sysfs");
    // Nodo fb real desde sysfs si difiere del clasico 29:0.
    let d = read("/sys/class/graphics/fb0/dev");
    if let Some((a, b)) = d.split_once(':') {
        if let (Ok(maj), Ok(min)) = (a.trim().parse::<u64>(), b.trim().parse::<u64>()) {
            node("/dev/graphics/fb0", maj, min);
            node("/dev/fb0", maj, min);
        }
    }
    let _ = fs::write("/sys/power/wake_lock", "asteroid-init");
    let _ = fs::write("/sys/class/graphics/fb0/blank", "0");
    if fb.is_none() { fb = Fb::open(); }
    log(&format!("etapa 2: proc/sys, fb {}", if fb.is_some() { "abierto" } else { "NO abre" }));
    if let Some(f) = fb.as_mut() { f.draw(2, 0, "SIN WATCHDOG AUN"); }
    // Watchdog DESPUES de pintar, alimentado en este mismo bucle.
    let mut wd: Option<File> = None;
    for p in ["/dev/watchdog", "/dev/watchdog0"] {
        match OpenOptions::new().write(true).custom_flags(0o4000).open(p) {
            Ok(f) => { log(&format!("watchdog abierto {p}")); wd = Some(f); break; }
            Err(e) => log(&format!("watchdog {p} no abre {e}")),
        }
    }
    if let Some(f) = wd.as_ref() {
        let mut timeout: i32 = 60;
        let rc = unsafe { ioctl(f.as_raw_fd(), 0xc0045706, &mut timeout as *mut i32) };
        log(&format!("watchdog settimeout rc={rc} timeout={timeout}"));
    }
    let wd_txt = if wd.is_some() { "WATCHDOG OK" } else { "SIN WATCHDOG" };
    if let Some(f) = fb.as_mut() { f.draw(3, t0.elapsed().as_secs(), wd_txt); }
    log("etapa 3: watchdog en bucle principal");
    // Storage solo ahora, acotado, para log persistente.
    for i in 1..32 { node(&format!("/dev/block/mmcblk0p{i}"), 179, i); }
    node("/dev/block/mmcblk1p1", 179, 33);
    let sd = mount_bounded("/dev/block/mmcblk1p1", "/external_sd", "vfat", 4);
    log(&format!("etapa 4: sd {}", if sd { "montada" } else { "no" }));
    if let Some(f) = fb.as_mut() { f.draw(4, t0.elapsed().as_secs(), if sd { "SD OK LOG" } else { "SD NO" }); }
    log("etapa 5: bucle vivo alimentando watchdog");
    let mut led_on = false;
    loop {
        // Latido LED teclas 1 Hz: vivo aunque fb no se vea. El
        // parpadeo rapido de panic del kernel es otra cosa.
        led_on = !led_on;
        for led in ["/sys/class/leds/button-backlight/brightness",
                    "/sys/class/leds/touchkey/brightness",
                    "/sys/class/sec/sec_touchkey/brightness"] {
            let _ = fs::write(led, if led_on { "255" } else { "0" });
        }
        if let Some(f) = wd.as_mut() {
            let _ = f.write_all(b"\0");
            unsafe { ioctl(f.as_raw_fd(), 0x80045705, 0usize) };
        }
        if fb.is_none() { fb = Fb::open(); }
        if let Some(f) = fb.as_mut() {
            f.draw(5, t0.elapsed().as_secs(), wd_txt);
        }
        std::thread::sleep(Duration::from_millis(500));
    }
}

fn main() {
    std::panic::set_hook(Box::new(|info| { log(&format!("PANICO: {info}")); }));
    loop {
        let r = std::panic::catch_unwind(run);
        if r.is_err() { log("run panico, reintentando"); }
        std::thread::sleep(Duration::from_secs(2));
    }
}
