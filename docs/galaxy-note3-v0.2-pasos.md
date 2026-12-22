# Asteroid-Rust v0.2 — Galaxy Note 3 (SM-N9005)

Primer frame: init Rust como PID 1 sobre kernel stock, sin Android
debajo. Dibuja pantalla ASTEROID 1080x1920, batería y cursor táctil,
y deja inventario en `asteroid-init.log` en SD/cache. Todavía no es
el sistema completo con apps: es el arranque verificado.

## Antes

1. Carga el móvil (no flashear con 5%).
2. Backup completo en TWRP 2.8.7.0.
3. Copia `asteroid-note3-twrp-v0.2.zip` a la SD.

## Instalar

1. TWRP 2.8.7.0 → Install → `asteroid-note3-twrp-v0.2.zip` → deslizar.
2. El instalador comprueba modelo, guarda backup del boot en
   `SD/asteroid-backup/`, sustituye solo `/init` en el ramdisk y
   verifica lo escrito. Si algo falla antes, aborta sin tocar boot.
   Partición boot: `/dev/block/mmcblk0p14` (o by-name si existe).
3. Reiniciar, sin wipe cache.

## Qué deberías ver

Pantalla azul con asteroide, «ASTEROID», SM-N9005 y batería.
Tocar mueve el cursor amarillo. Envía foto y `asteroid-init.log`
de la SD para el siguiente hito.

## Volver

TWRP → restaurar backup, o flashear el boot guardado en
`SD/asteroid-backup/` como imagen boot. También Odin con ROM oficial.

## Verificado aquí

Init y bootpatch armv7 musl estáticos compilados, zip `unzip -t` OK,
instalador simulado entero con boot.img falso de este modelo:
instala, verifica y deja backup. Hardware real sin probar todavía.
