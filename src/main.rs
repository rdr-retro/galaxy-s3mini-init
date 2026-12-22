//! Asteroid-Rust init (PID 1) — Galaxy S3 mini (GT-I8190, golden).
//! Adaptado del init del Galaxy M11: mismo patrón (kernel stock,
//! ramdisk sustituyendo solo /init, sistema en /cache/asteroid,
//! framebuffer + evdev), sin vbmeta/super/A-B (no existen aquí).
//! Estado: esqueleto v0.1, sin probar en hardware.

pub const MODEL: &str = "GT-I8190";
pub const CODENAME: &str = "golden";
pub const TWRP: &str = "2.6.3.0";
pub const SCREEN_W: u32 = 480;
pub const SCREEN_H: u32 = 800;
pub const SYSTEM_DIR: &str = "/cache/asteroid";
pub const FRAMEBUFFER: &str = "/dev/graphics/fb0";

fn main() {
    // PID 1 nunca sale: montar /proc /sys /dev, buscar sistema en
    // /cache/asteroid o SD, abrir fb0 (480x800) y evdev, Launcher.
    // TODO v0.2: inventario real (particiones by-name, fb, evdev,
    // batería /sys/class/power_supply) con log en SD externa.
    eprintln!("asteroid-init {MODEL} {SCREEN_W}x{SCREEN_H} TWRP {TWRP}");
}
