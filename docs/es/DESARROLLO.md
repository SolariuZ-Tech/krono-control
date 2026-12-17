# Krono Control — Guía de desarrollo

[Volver al README](../../README.es.md) · [English](../en/DEVELOPMENT.md) · [Català](../ca/DESENVOLUPAMENT.md)

## 1. Descripción del proyecto

Krono Control es una aplicación de escritorio desarrollada con Rust 2021. El `Cargo.toml` del repositorio identifica egui/eframe como framework de interfaz, serde/serde_json para la serialización y chrono para fechas y horas. Las dependencias específicas de Windows proporcionan integración con la bandeja del sistema, notificaciones e inicio automático.

Esta guía documenta el flujo público de compilación. No presupone módulos internos ni APIs que no estén documentados.

## 2. Requisitos

- Git.
- Toolchain de Rust y Cargo, instalados mediante [rustup](https://rustup.rs/).
- Un entorno de desarrollo de escritorio compatible.
- En Linux pueden ser necesarias bibliotecas nativas adicionales para el sistema de ventanas.

## 3. Clonar el repositorio

```bash
git clone https://github.com/SolariuZ-Tech/krono-control.git
cd krono-control
```

## 4. Compilar y ejecutar

Comprueba que el proyecto compila:

```bash
cargo check
```

Ejecuta la aplicación en modo desarrollo:

```bash
cargo run
```

Genera una compilación optimizada:

```bash
cargo build --release
```

La ruta documentada del ejecutable en Windows es:

```text
target/release/krono-control.exe
```

## 5. Crear el instalador de Windows

Instala `cargo-packager`:

```bash
cargo install cargo-packager --locked
```

Genera el paquete:

```bash
cargo packager --release
```

La configuración de empaquetado de `Cargo.toml` define `dist/` como carpeta de salida y NSIS como formato del instalador.

## 6. Dependencias y tecnologías

El manifiesto actual incluye, entre otras:

| Dependencia | Uso |
|---|---|
| `egui`, `eframe` | Interfaz de escritorio |
| `egui_extras` | Componentes adicionales de egui |
| `serde`, `serde_json` | Serialización de datos |
| `chrono` | Fechas y horas |
| `uuid` | Generación de UUID |
| `dirs` | Directorios específicos de cada plataforma |
| `rfd` | Diálogos nativos de archivos |
| `image` | Compatibilidad con imágenes PNG |
| `tray-icon` (Windows) | Bandeja del sistema |
| `notify-rust` (Windows) | Notificaciones de escritorio |
| `auto-launch` (Windows) | Integración con el inicio |
| `winresource` (compilación Windows) | Metadatos de recursos de Windows |

La aplicación no es un frontend web y no necesita Node.js para compilarse.

## 7. Flujo recomendado de contribución

1. Crea una rama para tu cambio.
2. Inspecciona los archivos fuente relevantes antes de editarlos.
3. Mantén los textos visibles coherentes en español, inglés y catalán.
4. Conserva la compatibilidad con los datos existentes al cambiar campos serializados.
5. Ejecuta `cargo fmt` y `cargo check`.
6. Genera una compilación release y prueba manualmente el flujo modificado.
7. Comprueba el guardado, cierre y nueva apertura de la aplicación.
8. Actualiza la documentación y las capturas cuando cambie el comportamiento visible.
9. Abre una pull request explicando el cambio y las pruebas realizadas.

Ejemplo:

```bash
git switch -c feature/descripcion-breve
cargo fmt
cargo check
cargo build --release
```

## 8. Datos de usuario y pruebas seguras

La aplicación guarda los datos en `krono_data.json`, junto al ejecutable. En Windows, si no se puede escribir en esa ubicación, utiliza `%APPDATA%\com.krono.control`.

Antes de probar importaciones, cambios de datos o migraciones:
- Haz una copia de seguridad de cualquier `krono_data.json` real.
- Siempre que sea posible, utiliza una copia de prueba separada de la aplicación y sus datos.
- No subas nunca datos personales ni copias de seguridad reales.

La exportación de plantillas incluye ajustes, asignaturas y horario, pero no faltas, tareas ni notas. Importar una plantilla reemplaza los datos actuales que representa.

## 9. Git e higiene del repositorio

Mantén `.gitignore` versionado para que todos los colaboradores compartan las mismas reglas. Revisa el archivo existente antes de modificarlo. Algunas entradas habituales para archivos locales o generados son:

```gitignore
/target/
/dist/
*.log
.env
.env.*
!.env.example
krono_data.json
.DS_Store
Thumbs.db
```

No ignores `Cargo.toml` ni `Cargo.lock` sin un motivo concreto. Si Git ya sigue un archivo, añadirlo a `.gitignore` no hará que deje de seguirlo:

```bash
git rm --cached ruta/al/archivo
```

## 10. Licencia

El repositorio incluye una licencia MIT. Lee el archivo `LICENSE` y conserva los avisos de copyright y permiso requeridos al redistribuir copias o partes sustanciales.

## 11. Lista de comprobación antes de publicar

- [ ] `cargo fmt` ejecutado.
- [ ] `cargo check` correcto.
- [ ] Compilación release correcta para el destino previsto.
- [ ] Flujos modificados probados manualmente.
- [ ] Guardado y carga probados.
- [ ] Compatibilidad con datos existentes revisada.
- [ ] Textos visibles actualizados en EN/ES/CA.
- [ ] Guía y capturas actualizadas.
- [ ] No se han incluido secretos, datos personales ni archivos generados.

## 12. Publicar una versión

1. Sube `version` en los **dos** sitios de `Cargo.toml`.
2. Ejecuta `cargo test` y después `cargo packager --release` (compila antes de empaquetar).
3. Crea en GitHub una release con el tag `vX.Y.Z`; su descripción se muestra a los usuarios al actualizar.
4. Sube `dist/krono-control_X.Y.Z_x64-setup.exe`. El actualizador necesita un archivo acabado en `-setup.exe`.
