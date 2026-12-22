//! Asteroid-Rust init (PID 1) — Galaxy Note 3 (SM-N9005, hlte).
//! Adaptado del init del Galaxy M11: mismo patrón (kernel stock,
//! ramdisk sustituyendo solo /init, sistema en /cache/asteroid,
//! framebuffer + evdev), sin vbmeta/super/A-B (no existen aquí).
//! Estado: esqueleto v0.1, sin probar en hardware.

pub const MODEL: &str = "SM-N9005";
pub const CODENAME: &str = "hlte";
pub const TWRP: &str = "2.8.7.0";
pub const SCREEN_W: u32 = 1080;
pub const SCREEN_H: u32 = 1920;
pub const SYSTEM_DIR: &str = "/cache/asteroid";
pub const FRAMEBUFFER: &str = "/dev/graphics/fb0";

fn main() {
    // PID 1 nunca sale: montar /proc /sys /dev, buscar sistema en
    // /cache/asteroid o SD, abrir fb0 (1080x1920) y evdev, Launcher.
    // TODO v0.2: inventario real (particiones by-name, fb, evdev,
    // batería /sys/class/power_supply) con log en SD externa.
    eprintln!("asteroid-init {MODEL} {SCREEN_W}x{SCREEN_H} TWRP {TWRP}");
}
