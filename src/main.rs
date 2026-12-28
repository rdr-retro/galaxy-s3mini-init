//! Asteroid-Rust init (PID 1) — Galaxy S3 mini (GT-I8190).
//! Kernel stock Samsung, sin Android debajo: monta proc/sys,
//! crea nodos /dev a mano (sin devtmpfs encima del ramdisk),
//! inventaria hardware en SD/cache, dibuja primer frame en fb0 y
//! queda vivo (PID 1 nunca sale). Tactil evdev mueve un cursor.
//!
//! Arreglo bootloop v0.6: `mount` declaraba `flags: u64`
//! (copiado del init aarch64 del M11). En armv7 `c_ulong` es de
//! 32 bits y un argumento de 64 bits va alineado a registro par:
//! el kernel leia `flags` de un registro de relleno y `data` del
//! hueco siguiente, asi que los montajes fallaban o hacian otra
//! cosa. Ahora `flags: u32`, errno logueado, montajes de
//! almacenamiento con timeout en hijo fork, watchdog abierto lo
//! primero y alimentado desde un hilo cada 500 ms (con
//! WDIOC_KEEPALIVE), SELinux a permisivo si viene enforcing,
//! wakelock, pantalla desblankeada y etapa dibujada en pantalla.
use std::ffi::CString;
use std::fs::{self, File, OpenOptions};
use std::io::{Read, Seek, SeekFrom, Write};
use std::os::unix::fs::OpenOptionsExt;
use std::os::unix::io::AsRawFd;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::time::{Duration, Instant};

pub const MODEL: &str = "GT-I8190";
pub const CODENAME: &str = "golden";
pub const TWRP: &str = "2.6.3.0";
pub const SCREEN_W: u32 = 480;
pub const SCREEN_H: u32 = 800;
pub const VERSION: &str = "v0.7 diagnostico";

static STAGE: AtomicU32 = AtomicU32::new(0);
static WATCHDOG_STARTED: AtomicBool = AtomicBool::new(false);

extern "C" {
    // OJO ABI armv7: c_ulong = u32. Con u64 el argumento se alinea
    // a registro par y desplaza flags/data (causa del bootloop).
    fn mount(src: *const std::os::raw::c_char, tgt: *const std::os::raw::c_char, fs: *const std::os::raw::c_char, flags: u32, data: *const std::os::raw::c_char) -> i32;
    // dev_t en musl es u64 y va en par de registros tras path/mode:
    // el valor codificado cabe en 32 bits y el alto va a cero.
    fn mknod(path: *const std::os::raw::c_char, mode: u32, dev: u64) -> i32;
    fn open(path: *const std::os::raw::c_char, flags: i32, ...) -> i32;
    fn dup2(oldfd: i32, newfd: i32) -> i32;
    fn dup(oldfd: i32) -> i32;
    fn write(fd: i32, buf: *const std::os::raw::c_void, count: usize) -> isize;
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

fn stage(msg: &str) {
    // kmsg: visible en consola serie/last_kmsg aunque no haya
    // storage montado todavia.
    if let Ok(mut f) = OpenOptions::new().write(true).open("/dev/kmsg") {
        let _ = writeln!(f, "<6>asteroid-init: {msg}");
    }
    // Log por etapas sin sync(): un sync colgado en SD/cache no
    // puede parar el arranque (ni dejar el watchdog sin comer,
    // aunque ahora lo alimenta su propio hilo).
    for dir in ["", "/external_sd", "/cache"] {
        let path = format!("{dir}/asteroid-stage.log");
        if let Ok(mut f) = OpenOptions::new().create(true).append(true).open(&path) {
            let _ = writeln!(f, "{msg}");
        }
    }
}
fn stage_num(n: u32, msg: &str) {
    STAGE.store(n, Ordering::Relaxed);
    stage(&format!("etapa {n}: {msg}"));
}

fn is_mounted(tgt: &str) -> bool {
    read("/proc/mounts").lines().any(|l| l.split_whitespace().nth(1) == Some(tgt))
}
fn do_mount(src: &str, tgt: &str, fstype: &str) -> bool {
    if is_mounted(tgt) { return true; }
    let _ = fs::create_dir_all(tgt);
    let rc = unsafe { mount(c(src).as_ptr(), c(tgt).as_ptr(), c(fstype).as_ptr(), 0, std::ptr::null()) };
    if rc != 0 {
        stage(&format!("mount {src} ({fstype}) en {tgt} fallo errno {}", errno()));
        false
    } else {
        stage(&format!("mount {src} ({fstype}) en {tgt} ok"));
        true
    }
}
/// mount con timeout real en hijo fork: si el syscall se atasca
/// (cache/SD que no responde) se mata al hijo y PID 1 sigue vivo.
fn mount_bounded(src: &str, tgt: &str, fstype: &str, secs: u64) -> bool {
    if is_mounted(tgt) { return true; }
    let _ = fs::create_dir_all(tgt);
    // CStrings antes del fork: el hijo solo hace mount + _exit,
    // sin tocar malloc ni locks con el hilo del watchdog vivo.
    let (cs, ct, cf) = (c(src), c(tgt), c(fstype));
    let pid = unsafe { fork() };
    if pid == 0 {
        let rc = unsafe { mount(cs.as_ptr(), ct.as_ptr(), cf.as_ptr(), 0, std::ptr::null()) };
        // errno codificado en el exit code (1..=200) para loguearlo.
        unsafe { _exit(if rc == 0 { 0 } else { errno().clamp(1, 200) }) }
    }
    if pid < 0 {
        stage(&format!("fork mount {src} en {tgt} fallo errno {}, intento directo", errno()));
        return do_mount(src, tgt, fstype);
    }
    let deadline = Instant::now() + Duration::from_secs(secs);
    loop {
        let mut status: i32 = 0;
        let r = unsafe { waitpid(pid, &mut status, 1 /* WNOHANG */) };
        if r == pid {
            let code = (status >> 8) & 0xff;
            let ok = status & 0x7f == 0 && code == 0;
            if ok { stage(&format!("mount {src} ({fstype}) en {tgt} ok")); }
            else { stage(&format!("mount {src} ({fstype}) en {tgt} fallo errno {code}")); }
            return ok;
        }
        if Instant::now() >= deadline {
            stage(&format!("mount {src} ({fstype}) en {tgt} TIMEOUT {secs}s, sigo"));
            unsafe { kill(pid, 9); let mut st: i32 = 0; waitpid(pid, &mut st, 0); }
            return is_mounted(tgt);
        }
        std::thread::sleep(Duration::from_millis(50));
    }
}

fn node(path: &str, major: u64, minor: u64) {
    if let Some(p) = std::path::Path::new(path).parent() { let _ = fs::create_dir_all(p); }
    // huge_encode_dev del kernel
    let dev = (minor & 0xff) | (major << 8) | ((minor & !0xff) << 12);
    unsafe { mknod(c(path).as_ptr(), 0o20666, dev); }
}
/// Nodo con major:minor REAL de sysfs (sin devtmpfs que lo cree).
fn node_from_sysfs(sysfs_dev: &str, path: &str) {
    let d = read(sysfs_dev);
    if let Some((a, b)) = d.split_once(':') {
        if let (Ok(maj), Ok(min)) = (a.trim().parse::<u64>(), b.trim().parse::<u64>()) {
            node(path, maj, min);
            return;
        }
    }
}
fn create_nodes() {
    // Sin devtmpfs sobre /dev: tapaba los nodos stock del ramdisk.
    node("/dev/console", 5, 1); node("/dev/tty", 5, 0);
    node("/dev/null", 1, 3); node("/dev/zero", 1, 5);
    node("/dev/kmsg", 1, 11);
    node("/dev/watchdog", 10, 130); node("/dev/watchdog0", 10, 130);
    node_from_sysfs("/sys/class/graphics/fb0/dev", "/dev/graphics/fb0");
    node_from_sysfs("/sys/class/graphics/fb0/dev", "/dev/fb0");
    node("/dev/graphics/fb0", 29, 0); node("/dev/fb0", 29, 0);
    for i in 0..16 {
        node_from_sysfs(&format!("/sys/class/input/event{i}/dev"), &format!("/dev/input/event{i}"));
        node(&format!("/dev/input/event{i}"), 13, 64 + i);
    }
    // Bloques: major:minor real de cada /sys/class/block/*
    if let Ok(rd) = fs::read_dir("/sys/class/block") {
        for e in rd.flatten() {
            let name = e.file_name().to_string_lossy().to_string();
            node_from_sysfs(&format!("/sys/class/block/{name}/dev"), &format!("/dev/block/{name}"));
        }
    }
    node("/dev/block/mmcblk0", 179, 0);
    for i in 1..32 { node(&format!("/dev/block/mmcblk0p{i}"), 179, i); }
    node("/dev/block/mmcblk1", 179, 32);
    for i in 1..8 { node(&format!("/dev/block/mmcblk1p{i}"), 179, 32 + i); }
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

/// Watchdog lo primero y en hilo propio: si el bucle principal se
/// atasca (mount, dibujo, tactil), el SoC no reinicia en bucle y
/// la pantalla sigue diciendo en que etapa se quedo.
fn start_watchdog() {
    if WATCHDOG_STARTED.swap(true, Ordering::Relaxed) { return; }
    node("/dev/watchdog", 10, 130);
    node("/dev/watchdog0", 10, 130);
    let mut opened: Option<File> = None;
    for p in ["/dev/watchdog", "/dev/watchdog0"] {
        match OpenOptions::new().write(true).custom_flags(0o4000 /* O_NONBLOCK */).open(p) {
            Ok(f) => { stage(&format!("watchdog abierto en {p}")); opened = Some(f); break; }
            Err(e) => stage(&format!("watchdog {p} no abre: {e}")),
        }
    }
    let Some(mut f) = opened else { stage("watchdog ausente"); return; };
    // Timeout a 30 s si el driver lo permite (WDIOC_SETTIMEOUT).
    let mut timeout: i32 = 30;
    let rc = unsafe { ioctl(f.as_raw_fd(), 0xc0045706, &mut timeout as *mut i32) };
    stage(&format!("watchdog settimeout rc={rc} timeout={timeout}"));
    let spare_fd = unsafe { dup(f.as_raw_fd()) };
    let spawned = std::thread::Builder::new().name("watchdog".into()).spawn(move || {
        loop {
            // Cualquier byte salvo 'V' alimenta; y WDIOC_KEEPALIVE.
            let _ = f.write_all(b"\0");
            unsafe { ioctl(f.as_raw_fd(), 0x80045705, 0usize) };
            std::thread::sleep(Duration::from_millis(500));
        }
    });
    match spawned {
        Ok(_) => stage("watchdog hilo alimentando cada 500ms"),
        Err(e) => {
            // Sin hilo que alimente, un watchdog abierto mata el
            // movil en bucle: magic close 'V' lo desactiva.
            stage(&format!("watchdog hilo no arranca: {e}, magic close"));
            if spare_fd >= 0 { unsafe { write(spare_fd, b"V".as_ptr() as *const std::os::raw::c_void, 1); close(spare_fd); } }
        }
    }
}

fn selinux_permissive() {
    mount_bounded("selinuxfs", "/sys/fs/selinux", "selinuxfs", 3);
    mount_bounded("selinuxfs", "/selinux", "selinuxfs", 3);
    for path in ["/sys/fs/selinux/enforce", "/selinux/enforce"] {
        let enforce = read(path);
        if enforce.is_empty() { continue; }
        stage(&format!("selinux {path} enforce={enforce}"));
        if enforce == "1" {
            match fs::write(path, "0") {
                Ok(()) => stage(&format!("selinux {path} ahora enforce={}", read(path))),
                Err(e) => stage(&format!("selinux no pude poner permisivo: {e}")),
            }
        }
    }
}
fn wakelock_and_screen() {
    // Sin wakelock el kernel Samsung puede suspender/blankear.
    let _ = fs::write("/sys/power/wake_lock", "asteroid-init");
    let _ = fs::write("/sys/class/graphics/fb0/blank", "0");
    if let Ok(rd) = fs::read_dir("/sys/class/backlight") {
        for e in rd.flatten() {
            let max = read(&format!("{}/max_brightness", e.path().display()));
            if !max.is_empty() {
                let _ = fs::write(format!("{}/brightness", e.path().display()), &max);
            }
        }
    }
}

fn log_inventory() -> String {
    let mut s = String::new();
    s += &format!("Asteroid-Rust init {VERSION}\nmodelo={MODEL} codename={CODENAME} twrp={TWRP}\n");
    s += &format!("cmdline={}\n", read("/proc/cmdline"));
    s += &format!("fb virtual_size={} bpp={} stride={}\n",
        read("/sys/class/graphics/fb0/virtual_size"),
        read("/sys/class/graphics/fb0/bits_per_pixel"),
        read("/sys/class/graphics/fb0/stride"));
    s += &format!("selinux enforce sys={} raiz={}\n",
        read("/sys/fs/selinux/enforce"), read("/selinux/enforce"));
    s += "--- mounts ---\n"; s += &read("/proc/mounts");
    s += "\n--- /proc/partitions ---\n";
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
    // cache por PARTNAME en sysfs; SD externa mmcblk1p1 vfat/exfat.
    // Todo con timeout: un mount colgado no para el arranque.
    let mut cache_dev = String::new();
    if let Ok(rd) = fs::read_dir("/sys/block") {
        for e in rd.flatten() {
            if let Ok(sub) = fs::read_dir(e.path()) {
                for p in sub.flatten() {
                    let ue = read(&format!("{}/uevent", p.path().display()));
                    if ue.contains("PARTNAME=cache") || ue.contains("PARTNAME=CACHE") {
                        cache_dev = p.file_name().to_string_lossy().to_string();
                    }
                }
            }
        }
    }
    if !cache_dev.is_empty() {
        node_from_sysfs(&format!("/sys/class/block/{cache_dev}/dev"), &format!("/dev/block/{cache_dev}"));
        let dev = format!("/dev/block/{cache_dev}");
        if !mount_bounded(&dev, "/cache", "ext4", 4) {
            mount_bounded(&dev, "/cache", "f2fs", 4);
        }
    } else {
        stage("cache no encontrada por PARTNAME");
    }
    node_from_sysfs("/sys/class/block/mmcblk1p1/dev", "/dev/block/mmcblk1p1");
    if !mount_bounded("/dev/block/mmcblk1p1", "/external_sd", "vfat", 4) {
        mount_bounded("/dev/block/mmcblk1p1", "/external_sd", "exfat", 4);
    }
}

// fuente 5x7 minima (solo mayusculas/digitos necesarios)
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
        '4' => [0x02,0x06,0x0A,0x12,0x1F,0x02,0x02],
        '5' => [0x1F,0x10,0x1E,0x01,0x01,0x11,0x0E],
        '6' => [0x06,0x08,0x10,0x1E,0x11,0x11,0x0E],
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
        // FBIOBLANK = 0x4611, FB_BLANK_UNBLANK = 0
        unsafe { ioctl(f.as_raw_fd(), 0x4611, 0usize) };
        Some(Fb { f, w, h, stride, bpp })
    }
    fn draw(&mut self, battery: &str, cx: u32, cy: u32) {
        let stage_n = STAGE.load(Ordering::Relaxed);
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
            let t = y * 40 / self.h.max(1);
            for x in 0..self.w { put(&mut buf, x, y, 4, 8 + t as u8, 24 + (t*2) as u8); }
        }
        // asteroide: circulo con aura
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
        let text = |buf: &mut [u8], s: &str, y0: u32, sc: u32, r: u8, g: u8, b: u8| {
            let tw = s.len() as u32 * 6 * sc;
            let mut x0 = self.w.saturating_sub(tw) / 2;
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
        text(&mut buf, "ASTEROID", self.h/2, scale, 255, 255, 255);
        text(&mut buf, MODEL, self.h/2 + 10*scale, scale, 160, 200, 255);
        text(&mut buf, &format!("BAT {battery}%"), self.h/2 + 20*scale, scale, 160, 255, 190);
        text(&mut buf, VERSION, self.h/2 + 30*scale, scale, 140, 160, 200);
        // Etapa en grande: una foto dice hasta donde llego el
        // arranque aunque no haya log en SD.
        text(&mut buf, &format!("ETAPA {stage_n}"), self.h/2 + 42*scale, scale * 2, 255, 220, 60);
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
fn draw_now(fb: &mut Option<Fb>, cx: u32, cy: u32) {
    if fb.is_none() { *fb = Fb::open(); }
    if fb.is_some() {
        let bat = battery();
        let drawn = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            if let Some(f) = fb.as_mut() { f.draw(&bat, cx, cy); }
        }));
        if drawn.is_err() { stage("draw panico, fb desactivado"); *fb = None; }
    }
}

fn run() {
    reopen_fds();
    // ETAPA 0 antes que nada: si el kernel ejecuta nuestro init,
    // esto queda en kmsg aunque todo lo demas falle.
    stage_num(0, "init ejecutado por el kernel");
    start_watchdog();
    stage_num(1, "init vivo, watchdog en hilo");
    do_mount("proc", "/proc", "proc");
    do_mount("sysfs", "/sys", "sysfs");
    create_nodes();
    reopen_fds();
    // Storage PRONTO: sin esto el log de etapas vive en ramdisk
    // y se pierde al reiniciar (por eso v0.6 no dejo log).
    mount_storage();
    stage_num(2, "proc/sys/nodos/storage temprano (sin devtmpfs)");
    selinux_permissive();
    wakelock_and_screen();
    let (mut cx, mut cy) = (SCREEN_W/2, SCREEN_H/2);
    let mut fb = Fb::open();
    if fb.is_none() { stage("fb0 no abre todavia"); }
    draw_now(&mut fb, cx, cy);
    stage_num(3, "primer frame intentado");
    draw_now(&mut fb, cx, cy);
    let inv = log_inventory();
    for dir in ["/external_sd", "/cache"] {
        let _ = fs::write(format!("{dir}/asteroid-init.log"), &inv);
    }
    stage_num(4, "inventario escrito");
    // tactil: primer event que responda, lectura no bloqueante
    let mut touch: Option<File> = None;
    for i in 0..16 {
        if let Ok(f) = OpenOptions::new().read(true).custom_flags(0o4000 /*O_NONBLOCK*/)
            .open(format!("/dev/input/event{i}")) { touch = Some(f); break; }
    }
    stage_num(5, "fb/tactil listos");
    draw_now(&mut fb, cx, cy);
    stage_num(6, "bucle principal");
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
            wakelock_and_screen();
            draw_now(&mut fb, cx, cy);
        }
        tick = tick.wrapping_add(1);
        std::thread::sleep(Duration::from_millis(100));
    }
}

fn main() {
    // PID 1 inmortal: si run() entra en panico o vuelve, se
    // reintenta; el hilo del watchdog sigue alimentando. Salir
    // seria kernel panic = bucle de reinicio.
    std::panic::set_hook(Box::new(|info| {
        stage(&format!("PANICO: {info}"));
    }));
    reopen_fds();
    start_watchdog();
    loop {
        let r = std::panic::catch_unwind(run);
        if r.is_err() { stage("run panico, reintentando"); }
        std::thread::sleep(Duration::from_secs(2));
    }
}
