# silencio-ai

Configurador de ecosistema de agentes IA escrito en Rust. Instala, sincroniza y mantiene la configuración de asistentes de código (Claude Code, Cursor, OpenCode, y más) de forma segura, idempotente y con soporte de dry-run.

Consulta [`AGENTS.md`](AGENTS.md) para la arquitectura y los principios de diseño.

## Requisitos

- [Rust](https://www.rust-lang.org/tools/install) 1.75 o superior (edición 2021) con `cargo`.
- Git.
- Sistema operativo Linux, macOS o WSL.

Comprueba tu versión de Rust:

```bash
rustc --version
cargo --version
```

Si no tienes Rust instalado:

```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```

## Instalación

### 1. Clonar el repositorio

```bash
git clone <URL-del-repositorio> silencio-ai
cd silencio-ai
```

### 2. Compilar el proyecto

Compilación de desarrollo:

```bash
cargo build
```

Compilación optimizada (release):

```bash
cargo build --release
```

El binario queda en:

- Desarrollo: `target/debug/silencio-ai`
- Release: `target/release/silencio-ai`

### 3. (Opcional) Instalar el binario en el sistema

Para poder ejecutar `silencio-ai` desde cualquier carpeta:

```bash
cargo install --path crates/silencio-ai-cli
```

Esto instala el binario en `~/.cargo/bin`. Asegúrate de que esa ruta está en tu `PATH`:

```bash
export PATH="$HOME/.cargo/bin:$PATH"
```

### 4. Verificar la instalación

```bash
silencio-ai --help
```

Si no instalaste el binario, ejecútalo con cargo:

```bash
cargo run -- --help
```

## Uso básico

Todos los comandos aceptan `--dry-run` para previsualizar los cambios sin escribir nada.

### Inicializar configuración en un proyecto

```bash
silencio-ai init
```

Crea la carpeta `.ai/` y un `AGENTS.md` base.

### Detectar herramientas de IA instaladas

```bash
silencio-ai detect
```

Solo lectura; no modifica archivos.

### Generar el registro de skills

```bash
silencio-ai registry refresh
silencio-ai registry inspect
```

### Instalar componentes para un agente

```bash
# Previsualizar (recomendado la primera vez)
silencio-ai --dry-run install --agent cursor --preset full

# Aplicar
silencio-ai install --agent cursor --preset minimal
```

Presets disponibles: `minimal`, `developer`, `full`, `custom`.

Agentes soportados actualmente: `cursor`, `claude-code`, `opencode`.

En **OpenCode**, el preset `developer`/`full` instala además el primary agent `silencio-orchestrator` en `~/.config/opencode/agent/` (visible con Tab junto a Plan/Build).

### Validar la instalación

```bash
silencio-ai doctor
```

### Actualizar silencio-ai

Descarga e instala la última versión desde GitHub Releases (con barra de progreso):

```bash
# Solo comprobar si hay actualización
silencio-ai --dry-run update

# Aplicar actualización
silencio-ai update

# Reinstalar aunque ya estés al día
silencio-ai update --force
```

Requiere que el repositorio tenga releases publicadas (tag `v*` con binarios por plataforma).

### Gestión de backups

```bash
silencio-ai backup list
silencio-ai backup restore --backup <ruta> --target <ruta>
```

### Interfaz interactiva (TUI)

```bash
silencio-ai tui
```

## Desarrollo

Ejecutar la batería de comprobaciones de calidad:

```bash
cargo fmt
cargo clippy --all-targets --all-features -- -D warnings
cargo test --all
```

## Estructura del proyecto

```txt
crates/
  silencio-ai-cli    # Interfaz de línea de comandos
  silencio-ai-core   # Lógica de dominio (detección, planificación, instalación)
  silencio-ai-tui    # Interfaz interactiva opcional
skills/              # Skills de ejemplo
assets/              # Plantillas embebidas (dentro del crate core)
```

## Licencia

MIT
