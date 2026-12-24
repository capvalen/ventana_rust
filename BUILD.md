# Compilación (Build)

## Linux

### Requisitos
- Rust instalado con `rustup` (`~/.cargo/bin`).
- Si `cargo` no se encuentra, agregar al PATH:

```bash
export PATH="$HOME/.cargo/bin:$PATH"
# Permanente:
echo 'export PATH="$HOME/.cargo/bin:$PATH"' >> ~/.bashrc
```

### Compilar y ejecutar
```bash
cd ~/Proyectos/ventana_rust

# Debug (rápido, para desarrollo) -> target/debug/ventana_rust
cargo build

# Release (optimizado, para distribuir) -> target/release/ventana_rust
cargo build --release

# Ejecutar
./target/release/ventana_rust
# o compilar y ejecutar en un paso:
cargo run --release
```

La primera compilación tarda varios minutos porque compila todas las dependencias. Las siguientes son incrementales: solo se recompila este crate (y lo que haya cambiado), así
que suelen tardar segundos. Si cambiás dependencias o `Cargo.toml`, o corrés `cargo clean`,
puede volver a compilar más crates.

### Opcionales
```bash
cargo clean                         # borra target/ (obliga a recompilar todo)
strip target/release/ventana_rust   # reduce el tamaño del binario
ldd target/release/ventana_rust     # ver librerías dinámicas que necesita
```

### Optimizar y reducir el tamaño del build

#### 1. Quitar símbolos sin recompilar (rápido)
```bash
strip target/release/ventana_rust
```
El binario release sale con símbolos de depuración; `strip` los elimina y reduce bastante
el tamaño. En macOS/Windows (MinGW) también existe `strip`.

#### 2. Perfil release en `Cargo.toml`
Agregar al final de `Cargo.toml`:

```toml
[profile.release]
opt-level = "s"      # "z" = priorizar tamaño, "s" = equilibrio, 3 = máxima velocidad
lto = "thin"         # "fat" o true = más optimización (build más lento)
codegen-units = 1    # más optimización (build más lento)
panic = "abort"      # binario más chico, sin unwinding
strip = true         # elimina símbolos automáticamente
```

Luego `cargo build --release`.

Trade-offs:
- `opt-level = "z"` / `"s"` y `panic = "abort"` reducen tamaño a costa de rendimiento o
  comportamiento en pánicos.
- `lto = "thin"` (o `"fat"`) y `codegen-units = 1` mejoran la optimización pero hacen el
  build más lento.
- Para depurar, usar `strip = false` y `panic = "unwind"`.

#### 3. Otras ideas
- `cargo tree` para revisar dependencias y evitar features innecesarias.
- `cargo bloat --release` (instalable con `cargo install cargo-bloat`) para ver qué
  crates/funciones ocupan más tamaño.
- `upx --best target/release/ventana_rust` (opcional): comprime el binario, pero UPX suele disparar alertas de antivirus y agrega overhead de arranque; no conviene en todos los casos.

### Notas de distribución (Linux)
- Necesita glibc compatible con la máquina destino (compilar en distro igual o más vieja,
  o empaquetar como AppImage/Flatpak/Docker).
- Usa X11/Wayland/OpenGL del sistema; no es un binario estático autocontenido.
- Los assets (`assets/cut-fondo.png`, `assets/cut.svg`) se embeben con `include_bytes!`,
  no hace falta copiar `assets/` junto al ejecutable.

---

## Windows (.exe)

Hay tres caminos. No es obligatorio compilar en Windows.

### Opción A: compilar en Windows (recomendado)
1. Instalar Rust desde <https://rustup.rs> (toolchain MSVC por defecto).
2. Instalar **Visual Studio Build Tools** con el workload
   "Desarrollo para escritorio con C++" (incluye MSVC y Windows SDK).
3. En una terminal (PowerShell) dentro del proyecto:

```powershell
cd ruta\a\ventana_rust
cargo build --release
```

Salida: `target\release\ventana_rust.exe`.

> Para que el `.exe` también tenga ícono en el Explorador de Windows (además del ícono
> de ventana/taskbar que ya se asigna en tiempo de ejecución), se agrega un recurso
> `winres`/`embed-resource` en un `build.rs`. Es opcional.

### Opción B: cross-compilar desde Linux (GNU/mingw)
1. Agregar el target:

```bash
rustup target add x86_64-pc-windows-gnu
```

2. Instalar el linker de MinGW:
   - Debian/Ubuntu: `sudo apt install gcc-mingw-w64-x86-64`
   - Fedora: `sudo dnf install mingw64-gcc`

3. Crear `.cargo/config.toml` en el proyecto:

```toml
[target.x86_64-pc-windows-gnu]
linker = "x86_64-w64-mingw32-gcc"
ar = "x86_64-w64-mingw32-ar"
```

4. Compilar:

```bash
cargo build --release --target x86_64-pc-windows-gnu
```

Salida: `target/x86_64-pc-windows-gnu/release/ventana_rust.exe`.

Opcional, para no depender de DLLs de runtime en la PC destino:

```bash
RUSTFLAGS="-C target-feature=+crt-static" \
  cargo build --release --target x86_64-pc-windows-gnu
```

Conviene probarlo en Windows (o con Wine) porque el cross-compile no valida el runtime
completo, y alguna dependencia con código C puede fallar al enlazar.

### Opción C: GitHub Actions
Usar un workflow con `runs-on: windows-latest` que ejecute `cargo build --release` y
suba el `.exe` como artifact. Útil si no querés instalar toolchains de Windows ni
mantener una máquina Windows.

### Notas
- El binario de Windows no necesita `assets/` junto al `.exe` (están embebidos).
- Para `x86_64-pc-windows-gnu`, el resultado es un `.exe` de 64 bits; para MSVC el
  runtime de Visual C++ puede requerir redistribuible (o usar `+crt-static`).
- macOS necesita compilarse en macOS (o en CI con `macos-latest`); no hay cross-compile
  simple desde Linux para apps de escritorio.
