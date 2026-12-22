//! Asteroid-Rust init (PID 1) — Galaxy S3 mini (GT-I8190).
//! Kernel stock Samsung, sin Android debajo: monta proc/sys/dev,
//! inventaria hardware en SD/cache, dibuja primer frame en fb0 y
//! queda vivo (PID 1 nunca sale). Táctil evdev mueve un cursor.
use std::ffi::CString;
use std::fs::{self, File, OpenOptions};
use std::io::{Read, Seek, SeekFrom, Write};
use std::os::unix::fs::OpenOptionsExt;
use std::time::Duration;

pub const MODEL: &str = "GT-I8190";
pub const CODENAME: &str = "golden";
pub const TWRP: &str = "2.6.3.0";
pub const SCREEN_W: u32 = 480;
pub const SCREEN_H: u32 = 800;
pub const VERSION: &str = "v0.5 primer frame";

extern "C" {
    fn mount(src: *const std::os::raw::c_char, tgt: *const std::os::raw::c_char, fs: *const std::os::raw::c_char, flags: u64, data: *const std::os::raw::c_char) -> i32;
    fn mknod(path: *const std::os::raw::c_char, mode: u32, dev: u64) -> i32;
    fn sync();
    fn open(path: *const std::os::raw::c_char, flags: i32, ...) -> i32;
    fn dup2(oldfd: i32, newfd: i32) -> i32;
    fn close(fd: i32) -> i32;
    fn signal(signum: i32, handler: usize) -> usize;
}
fn c(s: &str) -> CString { CString::new(s).unwrap() }
fn do_mount(src: &str, tgt: &str, fstype: &str) {
    let _ = fs::create_dir_all(tgt);
    unsafe { mount(c(src).as_ptr(), c(tgt).as_ptr(), c(fstype).as_ptr(), 0, std::ptr::null()); }
}
fn node(path: &str, major: u64, minor: u64) {
    if let Some(p) = std::path::Path::new(path).parent() { let _ = fs::create_dir_all(p); }
    unsafe { mknod(c(path).as_ptr(), 0o20666, (major << 8) | minor); }
}

fn reopen_fds() {
    // PID 1 nunca debe morir por un fd roto: eprintln! con stderr
    // cerrado entra en panico. Reabrir 0/1/2 a consola o /dev/null.
    unsafe {
        signal(13, 1); // SIGPIPE = SIG_IGN
        for path in ["/dev/console", "/dev/null"] {
            let fd = open(c(path).as_ptr(), 0o2); // O_RDWR
            if fd >= 0 {
                dup2(fd, 0); dup2(fd, 1); dup2(fd, 2);
                if fd > 2 { close(fd); }
                return;
            }
        }
    }
}
fn stage(msg: &str) {
    // Log por etapas: rootfs primero, SD/cache cuando esten montados.
    for dir in ["/external_sd", "/cache", ""] {
        let path = format!("{dir}/asteroid-stage.log");
        if let Ok(mut f) = OpenOptions::new().create(true).append(true).open(&path) {
            let _ = writeln!(f, "{msg}");
            let _ = f.sync_all();
        }
    }
    unsafe { sync(); }
}
struct Watchdog(Option<File>);
impl Watchdog {
    fn open() -> Watchdog {
        node("/dev/watchdog", 10, 130);
        node("/dev/watchdog0", 10, 130);
        for p in ["/dev/watchdog", "/dev/watchdog0"] {
            if let Ok(f) = OpenOptions::new().write(true).custom_flags(0o4000).open(p) {
                stage("watchdog abierto");
                return Watchdog(Some(f));
            }
        }
        stage("watchdog ausente");
        Watchdog(None)
    }
    fn feed(&mut self) {
        if let Some(f) = self.0.as_mut() {
            // Cualquier byte salvo 'V' alimenta el watchdog.
            if f.write_all(b"\0").is_err() { self.0 = None; }
        }
    }
}
fn read(p: &str) -> String { fs::read_to_string(p).unwrap_or_default().trim().to_string() }

fn log_inventory() -> String {
    let mut s = String::new();
    s += &format!("Asteroid-Rust init {VERSION}\nmodelo={MODEL} codename={CODENAME} twrp={TWRP}\n");
    s += &format!("cmdline={}\n", read("/proc/cmdline"));
    s += &format!("fb virtual_size={} bpp={} stride={}\n",
        read("/sys/class/graphics/fb0/virtual_size"),
        read("/sys/class/graphics/fb0/bits_per_pixel"),
        read("/sys/class/graphics/fb0/stride"));
    s += "--- /proc/partitions ---\n";
    s += &read("/proc/partitions"); s += "\n--- particiones sysfs ---\n";
    if let Ok(rd) = fs::read_dir("/sys/block") {
        for e in rd.flatten() {
            let base = e.path();
            if let Ok(sub) = fs::read_dir(&base) {
                for p in sub.flatten() {
                    let ue = read(&format!("{}/uevent", p.path().display()));
                    if ue.contains("PARTNAME") {
                        s += &format!("{} {}\n", p.file_name().to_string_lossy(), ue.replace('\n', " "));
                    }
                }
            }
        }
    }
    s += "--- input ---\n"; s += &read("/proc/bus/input/devices");
    s += "\n--- power_supply ---\n";
    if let Ok(rd) = fs::read_dir("/sys/class/power_supply") {
        for e in rd.flatten() {
            s += &format!("{} capacity={} status={}\n", e.file_name().to_string_lossy(),
                read(&format!("{}/capacity", e.path().display())),
                read(&format!("{}/status", e.path().display())));
        }
    }
    s
}

fn mount_storage() {
    // cache por PARTNAME en sysfs; SD externa mmcblk1p1 vfat
    if let Ok(rd) = fs::read_dir("/sys/block") {
        for e in rd.flatten() {
            if let Ok(sub) = fs::read_dir(e.path()) {
                for p in sub.flatten() {
                    let ue = read(&format!("{}/uevent", p.path().display()));
                    if ue.contains("PARTNAME=cache") || ue.contains("PARTNAME=CACHE") {
                        let dev = format!("/dev/block/{}", p.file_name().to_string_lossy());
                        do_mount(&dev, "/cache", "ext4");
                    }
                }
            }
        }
    }
    do_mount("/dev/block/mmcblk1p1", "/external_sd", "vfat");
}

// fuente 5x7 mínima (solo mayúsculas/dígitos necesarios)
fn glyph(ch: char) -> [u8; 7] {
    match ch {
        'A' => [0x0E,0x11,0x11,0x1F,0x11,0x11,0x11],
        'B' => [0x1E,0x11,0x11,0x1E,0x11,0x11,0x1E],
        'C' => [0x0E,0x11,0x10,0x10,0x10,0x11,0x0E],
        'D' => [0x1C,0x12,0x11,0x11,0x11,0x12,0x1C],
        'E' => [0x1F,0x10,0x10,0x1E,0x10,0x10,0x1F],
        'F' => [0x1F,0x10,0x10,0x1E,0x10,0x10,0x10],
        'G' => [0x0E,0x11,0x10,0x17,0x11,0x11,0x0F],
        'H' => [0x11,0x11,0x11,0x1F,0x11,0x11,0x11],
        'I' => [0x0E,0x04,0x04,0x04,0x04,0x04,0x0E],
        'K' => [0x11,0x12,0x14,0x18,0x14,0x12,0x11],
        'L' => [0x10,0x10,0x10,0x10,0x10,0x10,0x1F],
        'M' => [0x11,0x1B,0x15,0x15,0x11,0x11,0x11],
        'N' => [0x11,0x19,0x15,0x13,0x11,0x11,0x11],
        'O' => [0x0E,0x11,0x11,0x11,0x11,0x11,0x0E],
        'P' => [0x1E,0x11,0x11,0x1E,0x10,0x10,0x10],
        'R' => [0x1E,0x11,0x11,0x1E,0x14,0x12,0x11],
        'S' => [0x0F,0x10,0x10,0x0E,0x01,0x01,0x1E],
        'T' => [0x1F,0x04,0x04,0x04,0x04,0x04,0x04],
        'U' => [0x11,0x11,0x11,0x11,0x11,0x11,0x0E],
        'V' => [0x11,0x11,0x11,0x11,0x11,0x0A,0x04],
        'X' => [0x11,0x0A,0x04,0x04,0x04,0x0A,0x11],
        'Y' => [0x11,0x11,0x0A,0x04,0x04,0x04,0x04],
        '0' => [0x0E,0x11,0x13,0x15,0x19,0x11,0x0E],
        '1' => [0x04,0x0C,0x04,0x04,0x04,0x04,0x0E],
        '2' => [0x0E,0x11,0x01,0x02,0x04,0x08,0x1F],
        '3' => [0x1F,0x02,0x04,0x02,0x01,0x11,0x0E],
        '5' => [0x1F,0x10,0x1E,0x01,0x01,0x11,0x0E],
        '7' => [0x1F,0x01,0x02,0x04,0x04,0x04,0x04],
        '8' => [0x0E,0x11,0x11,0x0E,0x11,0x11,0x0E],
        '9' => [0x0E,0x11,0x11,0x0F,0x01,0x11,0x0E],
        '-' => [0,0,0,0x1F,0,0,0],
        '.' => [0,0,0,0,0,0x0C,0x0C],
        '%' => [0x18,0x19,0x02,0x04,0x08,0x13,0x03],
        _ => [0; 7],
    }
}

struct Fb { f: File, w: u32, h: u32, stride: u32, bpp: u32 }
impl Fb {
    fn open() -> Option<Fb> {
        let vs = read("/sys/class/graphics/fb0/virtual_size");
        let mut it = vs.split(',').filter_map(|x| x.trim().parse::<u32>().ok());
        // virtual_size puede traer doble alto (double buffer): recortar
        // a la pantalla real y a un maximo seguro de memoria.
        let w = it.next().unwrap_or(SCREEN_W).clamp(1, SCREEN_W);
        let h = it.next().unwrap_or(SCREEN_H).clamp(1, SCREEN_H);
        let bpp: u32 = read("/sys/class/graphics/fb0/bits_per_pixel").parse().unwrap_or(32).clamp(16, 32);
        let min_stride = w * bpp / 8;
        let stride: u32 = read("/sys/class/graphics/fb0/stride").parse().unwrap_or(min_stride)
            .clamp(min_stride, min_stride * 2);
        if (stride as u64) * (h as u64) > 32 * 1024 * 1024 { return None; }
        let f = OpenOptions::new().read(true).write(true)
            .open("/dev/graphics/fb0").or_else(|_| OpenOptions::new().read(true).write(true).open("/dev/fb0")).ok()?;
        Some(Fb { f, w, h, stride, bpp })
    }
    fn draw(&mut self, battery: &str, cx: u32, cy: u32) {
        let bytes = (self.bpp / 8).max(2);
        let mut buf = vec![0u8; (self.stride * self.h) as usize];
        let put = |buf: &mut [u8], x: u32, y: u32, r: u8, g: u8, b: u8| {
            if x >= self.w || y >= self.h { return; }
            let o = (y * self.stride + x * bytes) as usize;
            if o + 4 <= buf.len() {
                if bytes >= 4 { buf[o]=b; buf[o+1]=g; buf[o+2]=r; buf[o+3]=255; }
                else { let v: u16 = (((r as u16)>>3)<<11)|(((g as u16)>>2)<<5)|((b as u16)>>3);
                       buf[o]=v as u8; buf[o+1]=(v>>8) as u8; }
            }
        };
        for y in 0..self.h {
            let t = y as u32 * 40 / self.h.max(1);
            for x in 0..self.w { put(&mut buf, x, y, 4, 8 + t as u8, 24 + (t*2) as u8); }
        }
        // asteroide: círculo con aura
        let (ccx, ccy, rad) = (self.w/2, self.h/3, self.w/6);
        for y in ccy.saturating_sub(rad+30)..(ccy+rad+30).min(self.h) {
            for x in ccx.saturating_sub(rad+30)..(ccx+rad+30).min(self.w) {
                let dx = x as i32 - ccx as i32; let dy = y as i32 - ccy as i32;
                let d = ((dx*dx + dy*dy) as f32).sqrt() as u32;
                if d < rad { put(&mut buf, x, y, 200, 210, 225); }
                else if d < rad + 24 { put(&mut buf, x, y, 40, 140, 220); }
            }
        }
        let scale = (self.w / 160).max(2);
        let text = |buf: &mut [u8], s: &str, y0: u32, r: u8, g: u8, b: u8| {
            let tw = s.len() as u32 * 6 * scale;
            let mut x0 = self.w.saturating_sub(tw) / 2;
            for ch in s.chars() {
                let gl = glyph(ch.to_ascii_uppercase());
                for (row, bits) in gl.iter().enumerate() {
                    for col in 0..5 {
                        if bits & (0x10 >> col) != 0 {
                            for dy in 0..scale { for dx in 0..scale {
                                put(buf, x0 + col*scale + dx, y0 + row as u32*scale + dy, r, g, b);
                            }}
                        }
                    }
                }
                x0 += 6 * scale;
            }
        };
        text(&mut buf, "ASTEROID", self.h/2, 255, 255, 255);
        text(&mut buf, MODEL, self.h/2 + 10*scale, 160, 200, 255);
        text(&mut buf, &format!("BAT {battery}%"), self.h/2 + 20*scale, 160, 255, 190);
        for dy in 0..14 { for dx in 0..14 { put(&mut buf, cx+dx, cy+dy, 255, 220, 60); } }
        let _ = self.f.seek(SeekFrom::Start(0));
        let _ = self.f.write_all(&buf);
    }
}

fn battery() -> String {
    if let Ok(rd) = fs::read_dir("/sys/class/power_supply") {
        for e in rd.flatten() {
            let c = read(&format!("{}/capacity", e.path().display()));
            if !c.is_empty() { return c; }
        }
    }
    "?".into()
}

fn run() {
    reopen_fds();
    stage("etapa 1: init vivo");
    do_mount("proc", "/proc", "proc");
    stage("etapa 2: proc");
    do_mount("sysfs", "/sys", "sysfs");
    do_mount("devtmpfs", "/dev", "devtmpfs");
    node("/dev/console", 5, 1); node("/dev/tty", 5, 0);
    reopen_fds();
    stage("etapa 3: sys/dev");
    node("/dev/null", 1, 3); node("/dev/zero", 1, 5);
    node("/dev/graphics/fb0", 29, 0); node("/dev/fb0", 29, 0);
    for i in 0..16 { node(&format!("/dev/input/event{i}"), 13, 64 + i); }
    node("/dev/block/mmcblk0", 179, 0);
    for i in 1..32 { node(&format!("/dev/block/mmcblk0p{i}"), 179, i); }
    node("/dev/block/mmcblk1", 179, 32);
    for i in 1..8 { node(&format!("/dev/block/mmcblk1p{i}"), 179, 32 + i); }
    let mut wd = Watchdog::open(); wd.feed();
    mount_storage();
    stage("etapa 4: storage montado");
    let inv = log_inventory();
    for dir in ["/external_sd", "/cache"] {
        let _ = fs::write(format!("{dir}/asteroid-init.log"), &inv);
    }
    unsafe { sync(); }
    stage("etapa 5: inventario escrito");
    let mut fb = Fb::open();
    // táctil: primer event que responda, lectura no bloqueante
    let mut touch: Option<File> = None;
    for i in 0..16 {
        if let Ok(f) = OpenOptions::new().read(true).custom_flags(0o4000 /*O_NONBLOCK*/)
            .open(format!("/dev/input/event{i}")) { touch = Some(f); break; }
    }
    stage("etapa 6: fb/tactil, bucle principal");
    let (mut cx, mut cy) = (SCREEN_W/2, SCREEN_H/2);
    let mut tick = 0u32;
    loop {
        if let Some(t) = touch.as_mut() {
            let mut ev = [0u8; 16];
            while let Ok(n) = t.read(&mut ev) {
                if n < 16 { break; }
                let typ = u16::from_le_bytes([ev[8], ev[9]]);
                let code = u16::from_le_bytes([ev[10], ev[11]]);
                let val = i32::from_le_bytes([ev[12], ev[13], ev[14], ev[15]]);
                if typ == 3 && code == 0 && val >= 0 { cx = (val as u32).min(SCREEN_W); }
                if typ == 3 && code == 1 && val >= 0 { cy = (val as u32).min(SCREEN_H); }
                if typ == 3 && code == 53 && val >= 0 { cx = (val as u32).min(SCREEN_W); }
                if typ == 3 && code == 54 && val >= 0 { cy = (val as u32).min(SCREEN_H); }
            }
        }
        if tick % 20 == 0 {
            wd.feed();
            if fb.is_some() {
                let bat = battery();
                let drawn = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                    if let Some(f) = fb.as_mut() { f.draw(&bat, cx, cy); }
                }));
                if drawn.is_err() { stage("draw panico, fb desactivado"); fb = None; }
            } else { fb = Fb::open(); }
        }
        tick = tick.wrapping_add(1);
        std::thread::sleep(Duration::from_millis(100));
    }
}

fn main() {
    // PID 1 inmortal: si run() entra en panico o vuelve, se reintenta
    // alimentando el watchdog; salir = kernel panic = bucle de reinicio.
    std::panic::set_hook(Box::new(|_| {}));
    reopen_fds();
    loop {
        let r = std::panic::catch_unwind(run);
        if r.is_err() { stage("run panico, reintentando"); }
        let mut wd = Watchdog::open();
        for _ in 0..5 { wd.feed(); std::thread::sleep(Duration::from_secs(1)); }
    }
}
