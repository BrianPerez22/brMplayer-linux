<div align="center">

<img src="src-tauri/icons/128x128.png" alt="brMplayer" width="76" height="76" />

# brMplayer-linux

**App nativa de escritorio exclusivamente local para Arch Linux / CachyOS** — construida en **Rust + Tauri v2 (WebKitGTK)** reutilizando exactamente la interfaz de [brMplayer-web](https://github.com/BrianPerez22/brMplayer-web).

![Arch Linux](https://img.shields.io/badge/Arch%20Linux-CachyOS-1793D1?style=flat-square&logo=archlinux&logoColor=white)
![Tauri v2](https://img.shields.io/badge/Tauri-v2-FFC131?style=flat-square&logo=tauri&logoColor=black)
![Rust](https://img.shields.io/badge/Rust-native-000000?style=flat-square&logo=rust&logoColor=white)
![License MPL-2.0](https://img.shields.io/badge/License-MPL--2.0-fb7185?style=flat-square)

</div>

---

## Qué añade sobre la versión web

- **Misma interfaz, cero duplicación:** empaqueta el export estático (`out-desktop/`) generado por `brMplayer-web` sin duplicar un solo componente React.
- **Autogestión del core local:** al abrirse comprueba si `brMplayer` ya corre en `127.0.0.1:3010`; si no, lo arranca automáticamente en modo `local` (prioriza `/usr/bin/brmplayer` o `../brMplayer/target/{release,debug}/brmplayer`).
- **System Tray nativo (`libayatana-appindicator`):** cerrar la ventana la oculta a la bandeja para que la música siga sonando en segundo plano.
- **Selector nativo de carpetas:** diálogo GTK nativo (`rfd`) inyectado en `window.__BRM_PLATFORM__.pickFolder()`.
- **Notificaciones de escritorio:** vía D-Bus (`notify-rust`) cuando finaliza una descarga.
- **Sincronización opcional de paleta con Caelestia / matugen / pywal:** lee automáticamente el esquema activo desde:
  - `~/.local/state/caelestia/scheme.json`
  - `~/.cache/caelestia/scheme.json`
  - `~/.config/matugen/colors.json`
  - `~/.cache/wal/colors.json`

---

## Dependencias en Arch Linux / CachyOS

```bash
sudo pacman -S --needed \
  rust base-devel pkgconf webkit2gtk-4.1 gtk3 libayatana-appindicator \
  sqlite openssl ffmpeg yt-dlp deno nodejs npm
```

---

## Compilar y ejecutar en local

Con los repos hermanos `brMplayer`, `brMplayer-web` y `brMplayer-linux` en la misma carpeta:

```bash
# 1. Sincronizar la UI desde ../brMplayer-web (perfil desktop-local)
./scripts/sync-ui.sh

# 2. Compilar el cliente nativo
cargo build --release --manifest-path src-tauri/Cargo.toml

# 3. Ejecutar
./src-tauri/target/release/brmplayer-linux
```

## Instalar como paquete de Arch Linux (`PKGBUILD`)

```bash
cd packaging/arch
makepkg -si
```

Esto instala:
- `/usr/bin/brmplayer-linux`
- `/usr/share/applications/brmplayer-linux.desktop`
- `/usr/share/icons/hicolor/512x512/apps/brmplayer-linux.png`
- `/usr/share/licenses/brmplayer-linux/LICENSE`

---

## Ecosistema brMplayer

| Repositorio | Rol |
| --- | --- |
| [brMplayer](https://github.com/BrianPerez22/brMplayer) | Núcleo headless en Rust (biblioteca, `Range`, descargas, salas WS, autodetección local/servidor) |
| [brMplayer-web](https://github.com/BrianPerez22/brMplayer-web) | Interfaz única Next.js + React + Tailwind |
| [brMplayer-linux](https://github.com/BrianPerez22/brMplayer-linux) | App nativa local para Arch Linux / CachyOS (Tauri v2) |

## Licencia

MPL-2.0 — © 2026 Brian Perez.
