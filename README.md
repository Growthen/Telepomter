# Teleprompter (`teleprompter-rs`)

Aplicación de escritorio nativa, ligera y rápida escrita en Rust con `eframe` y `egui`.

## Características
- **Pantalla de configuración**: editor de guion multilínea con guardado automático entre sesiones, velocidad (`10–500 px/s`), tamaño (`16–120 pt`), ancho de columna (`30–100 %`), modo claro/oscuro y selector de fuente con botón `+` (o arrastrar y soltar `.ttf`/`.otf`).
- **Modo teleprompter**: inicia pausado a mitad de pantalla para comenzar cuando quieras, **Modo TDAH** con barras oscuras translúcidas de enfoque arriba y abajo, y atajos globales (`Espacio` para pausar/reanudar, `Esc` para volver).

---

## Sistemas y distribuciones soportadas

### Binarios precompilados (Releases)
- **Windows**: Windows 10 y Windows 11 (`x86_64`).
- **Linux (`x86_64`, compilado sobre Ubuntu 22.04 / glibc 2.35+)**:
  - Ubuntu `22.04` / `24.04`+
  - Debian `12 (Bookworm)`+
  - Linux Mint `21`+
  - Pop!_OS `22.04`+
  - Fedora `38`+
  - Arch Linux / Manjaro / EndeavourOS
  - openSUSE Tumbleweed
  - *(Compatible con sesiones X11 y Wayland con soporte OpenGL)*

### Compilando desde el código fuente
- Cualquier distribución de **Linux** (incluyendo versiones anteriores o arquitecturas ARM64), **Windows** y **macOS**.

---

## Instalación

### Opción 1: Descargar el binario listo (sin instalar Rust)

1. Ve a la pestaña **[Releases](https://github.com/Growthen/Teleponter/releases)** del repositorio.
2. Descarga el archivo correspondiente a tu sistema:
   - **Windows**: `teleprompter-rs-windows-x86_64.exe` — haz doble clic para abrirlo.
   - **Linux**: `teleprompter-rs-linux-x86_64` — dale permisos de ejecución y ábrelo:
     ```bash
     chmod +x teleprompter-rs-linux-x86_64
     ./teleprompter-rs-linux-x86_64
     ```

### Opción 2: Compilar desde código fuente

Requiere tener instalado [Rust (`rustup` / `cargo`)](https://rustup.rs/).

#### 1. Dependencias del sistema en Linux
*(En Windows y macOS no hace falta instalar dependencias adicionales.)*

- **Ubuntu / Debian / Linux Mint / Pop!_OS**:
  ```bash
  sudo apt update && sudo apt install -y \
    libgl1-mesa-dev libegl1-mesa-dev libxkbcommon-dev \
    libxcb-render0-dev libxcb-shape0-dev libxcb-xfixes0-dev \
    libwayland-dev libx11-dev pkg-config
  ```
- **Fedora**:
  ```bash
  sudo dnf install -y \
    mesa-libGL-devel mesa-libEGL-devel libxkbcommon-devel \
    libxcb-devel wayland-devel libX11-devel pkg-config
  ```
- **Arch Linux / Manjaro**:
  ```bash
  sudo pacman -S --needed \
    mesa libxkbcommon libxcb wayland libx11 pkgconf
  ```

#### 2. Clonar y compilar
```bash
git clone https://github.com/Growthen/Teleponter.git
cd Teleponter
cargo build --release
```
El ejecutable se generará en `target/release/teleprompter-rs` (`target\release\teleprompter-rs.exe` en Windows).

---

## Cómo publicar una nueva versión (para mantenedores)

Al crear y subir un tag que empiece por `v`, GitHub Actions compila y publica automáticamente los binarios de Windows y Linux en **Releases**:

```bash
git tag v0.1.0
git push origin v0.1.0
```

---

## Edge Cases y Casos Límite Conocidos

1. **Aviso de Windows SmartScreen (*"Windows protegió su PC"*)**
   - El ejecutable `.exe` no cuenta con un certificado comercial de firma de código (*Code Signing*).
   - **Solución**: haz clic en **"Más información"** → **"Ejecutar de todas formas"**.
2. **Linux antiguos con `glibc < 2.35` (ej. Ubuntu 20.04, Debian 11)**
   - El binario precompilado de Releases se genera sobre `ubuntu-22.04` (`glibc 2.35`). En distribuciones más antiguas fallará al arrancar con un error de versión de `GLIBC`.
   - **Solución**: usa la **Opción 2** para compilar desde el código fuente directamente en tu máquina.
3. **El botón `+` para añadir fuentes no abre el explorador en Linux minimalista**
   - El diálogo nativo (`rfd` con `xdg-portal`) depende de que exista `xdg-desktop-portal` activo en el entorno de escritorio. En gestores de ventanas minimalistas configurados manualmente (`i3`, `dwm`, `bspwm`, `sway` sin portal), el botón `+` puede no abrir ninguna ventana (la app no se cierra ni falla).
   - **Solución**: **arrastra y suelta** el archivo `.ttf` o `.otf` directamente encima de la ventana de configuración, o instala `xdg-desktop-portal` + `xdg-desktop-portal-gtk`.
4. **Distros Linux mínimas sin fuentes del sistema instaladas**
   - La app busca 4 fuentes base por sistema (`DejaVu Sans`, `Liberation Sans`, `Noto Sans`, `DejaVu Sans Mono` en Linux; `Segoe UI`, `Arial`, `Georgia`, `Consolas` en Windows; `Arial`, `Georgia`, `Verdana`, `Courier New` en macOS). Si falta alguna, la omite de forma segura y usa las 2 fuentes integradas de `egui` (`Integrada (Proportional)` / `Monospace`).
5. **Formatos de fuente y rutas movidas/eliminadas**
   - Solo se admiten archivos **`.ttf`** y **`.otf`** (los contenedores **`.ttc`** de macOS/Windows se ignoran).
   - Las fuentes personalizadas guardan la **ruta** en disco: si mueves o eliminas el archivo `.ttf`/`.otf`, la app lo omitirá silenciosamente al volver a abrirse sin fallar.
6. **Aceleración OpenGL en máquinas virtuales o Linux sin GPU**
   - `eframe` renderiza mediante OpenGL (`glow`). En máquinas virtuales sin aceleración 3D o drivers Mesa (`libgl1-mesa-dri`), la ventana puede no abrir o renderizar lento.
7. **Persistencia de datos**
   - El guion, configuración y rutas de fuentes se guardan localmente mediante el almacenamiento de `eframe` (`%APPDATA%\Teleprompter` en Windows, `~/.local/share/teleprompter` en Linux y `~/Library/Application Support/Teleprompter` en macOS).
