# Krono Control

> Aplicación de escritorio para estudiantes: gestiona faltas, horarios, tareas, exámenes y notas sin conexión y con los datos guardados en tu propio ordenador.

<p align="center">
  <img src="docs/assets/krono-logo.png" alt="Logotipo de Krono Control" width="160">
</p>

<p align="center">
  [English](README.md) · [Español](README.es.md) · [Català](README.ca.md)
</p>

<p align="center">
  ![Plataforma](https://img.shields.io/badge/plataforma-Windows-blue)
  ![Idiomas](https://img.shields.io/badge/idiomas-EN%20%7C%20ES%20%7C%20CA-brightgreen)
  ![Licencia](https://img.shields.io/badge/licencia-MIT-informational)
  ![Rust](https://img.shields.io/badge/desarrollado%20con-Rust-orange)
</p>

## ¿Qué es Krono Control?

Krono Control reúne en una aplicación de escritorio las herramientas habituales de organización académica. Está desarrollado con Rust y egui/eframe. No necesita navegador ni Node.js y su uso normal no requiere conexión a internet.

## Capturas de pantalla

> Añade tus propias capturas a `docs/assets/` y actualiza las rutas siguientes. Se recomienda PNG o WebP y nombres cortos, descriptivos y en minúsculas.

| Vista general | Control de faltas |
|---|---|
| ![Ventana principal](docs/assets/screenshots/overview.png) | ![Resumen de faltas](docs/assets/screenshots/attendance.png) |
| **Ventana principal** | **Totales de ausencias y margen disponible** |

| Horario de hoy | Horario semanal |
|---|---|
| ![Vista de hoy](docs/assets/screenshots/timetable-today.png) | ![Vista semanal](docs/assets/screenshots/timetable-week.png) |

| Tareas y exámenes | Notas |
|---|---|
| ![Tareas](docs/assets/screenshots/tasks.png) | ![Notas](docs/assets/screenshots/notes.png) |

| Ajustes | Importación y exportación de plantillas |
|---|---|
| ![Ajustes](docs/assets/screenshots/settings.png) | ![Plantillas](docs/assets/screenshots/templates.png) |

## Funciones principales

- Control de faltas por asignatura, con totales, porcentajes, indicadores y margen restante.
- Horario diario y semanal.
- Registro con un clic de faltas justificadas e injustificadas desde el horario de hoy.
- Tareas y exámenes con fechas límite y notificaciones.
- Notas tipo post-it, formato de texto, notas fijadas y vínculos opcionales con tareas.
- Interfaz en español, inglés y catalán.
- Importación y exportación de plantillas de horario.
- Bandeja del sistema, instancia única e integración con el inicio de Windows.

## Descargar

Descarga el instalador o el ejecutable portable desde **[GitHub Releases](https://github.com/SolariuZ-Tech/krono-control/releases)**.

- `krono-control_..._x64-setup.exe` — instalador (recomendado).
- `Krono-Control-portable.exe` — ejecutable portable, sin instalación.

## Documentación de usuario

- [User guide in English](docs/en/USER_GUIDE.md)
- [Guía de usuario en español](docs/es/GUIA_USUARIO.md)
- [Guia d'usuari en català](docs/ca/GUIA_USUARI.md)

## Desarrollo

El proyecto utiliza Rust 2021.

```bash
git clone https://github.com/SolariuZ-Tech/krono-control.git
cd krono-control
cargo build --release
```

En Windows, el ejecutable release se genera en `target/release/krono-control.exe`.

Para crear el instalador de Windows:

```bash
cargo install cargo-packager --locked
cargo packager --release
```

Consulta la [guía de desarrollo](docs/es/DESARROLLO.md).

## Datos y privacidad

Los datos se guardan localmente en `krono_data.json`, junto al ejecutable. Si esa carpeta no permite escribir, la aplicación utiliza `%APPDATA%\com.krono.control` en Windows.

Los cambios se guardan automáticamente. Haz copias de seguridad periódicas de `krono_data.json`. No compartas públicamente ese archivo si contiene información personal.

## Licencia

Krono Control se distribuye bajo la licencia MIT. Consulta [LICENSE](LICENSE).

## Enlaces del proyecto

- [Código fuente](https://github.com/SolariuZ-Tech/krono-control)
- [Versiones y descargas](https://github.com/SolariuZ-Tech/krono-control/releases)
- [Incidencias y errores](https://github.com/SolariuZ-Tech/krono-control/issues)
