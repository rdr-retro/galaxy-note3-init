# galaxy-note3-init — Asteroid-Rust en el Galaxy Note 3 (SM-N9005)

Init en Rust (PID 1) para arrancar Asteroid-Rust sobre el kernel
stock de Samsung, sin Android debajo. Mismo patrón que
`galaxy-m11-init`, adaptado a este modelo. **Sin probar en
hardware todavía.**

## Dispositivo

| | |
|---|---|
| Modelo | SM-N9005 (hlte) |
| SoC | Qualcomm Snapdragon 800 MSM8974, Krait 400 quad 2.3 GHz, Adreno 330 |
| RAM / almacenamiento | 3 GB / 32 GB |
| Pantalla | 1080×1920, densidad 3.0 (xxhdpi, 386 ppi) |
| Android / kernel stock | 4.3 de fábrica, hasta 5.0 / 3.4 (stock Samsung) |
| Arquitectura | armv7 (32 bits) → Rust `armv7-unknown-linux-musleabihf` |
| Recovery | TWRP 2.8.7.0 |

Sin vbmeta ni super: boot clásico v0 con ramdisk. Particiones por nombre en /dev/block/platform/msm_sdcc.1/by-name/. S Pen = segundo dispositivo evdev (Wacom), a inventariar. Botones físicos: Home, Menú, Atrás capacitivos.

## Diferencias con el M11

- Nada de vbmeta/AVB ni partición `super`: boot clásico.
- 32 bits: el binario es armv7 musl, no aarch64. Las apps con
  código nativo arm64 (p. ej. WhatsApp moderno) no correrán.
- Framebuffer clásico `/dev/graphics/fb0` y táctil evdev, a
  inventariar en el primer arranque (log en SD).

## Compilar

```bash
rustup target add armv7-unknown-linux-musleabihf
RUSTFLAGS="-C linker=rust-lld" cargo build --release --target armv7-unknown-linux-musleabihf
```

## Instalar

1. Backup completo en TWRP 2.8.7.0 y copia del boot original en SD.
2. TWRP → Install → zip Asteroid de este modelo. Sin wipe cache:
   el sistema vive en `/cache/asteroid`.
3. Reiniciar. Volver: restaurar boot desde TWRP u Odin con ROM oficial.

## Estado

v0.2 primer frame: init real (monta proc/sys/dev, inventario en
SD/cache, dibuja ASTEROID en fb0, cursor táctil evdev) y zip
TWRP flasheable `asteroid-note3-twrp-v0.2.zip` con instalador que sustituye solo
/init en el ramdisk, backup del boot en SD y verificación.
Simulado entero con boot.img falso; hardware real sin probar.
Pasos en `docs/`.

v0.4: arreglo "ramdisk no es gzip ()" — el formato del ramdisk lo
detecta `bootpatch` por magic (gzip/xz/lzma/bzip2/lz4/cpio), sin
depender de `od`, que en TWRP 2.8.7.0 devuelve vacío. Zip
`asteroid-note3-twrp-v0.4.zip`, simulado con `od` roto y 5 formatos.

v0.5: arreglo del bootloop (instalaba pero reiniciaba en bucle).
Bug ABI armv7 en `mount` (`flags: u64` copiado del init aarch64
del M11; en armv7 c_ulong es u32 y el argumento de 64 bits
desplazaba flags/data), watchdog en hilo propio cada 500 ms,
sin devtmpfs sobre /dev, SELinux a permisivo, montajes con
timeout, etapa dibujada en pantalla. Zip
`asteroid-note3-twrp-v0.5.zip`, instalador simulado 7/7.
