# Krono Control

> A desktop app for students to manage attendance, class schedules, assignments, exams and notes — offline, with data stored on your own computer.

<p align="center">
  <img src="docs/assets/krono-logo.png" alt="Krono Control logo" width="160">
</p>

<p align="center">
  [English](README.md) · [Español](README.es.md) · [Català](README.ca.md)
</p>

<p align="center">
  ![Platform](https://img.shields.io/badge/platform-Windows-blue)
  ![Language](https://img.shields.io/badge/languages-EN%20%7C%20ES%20%7C%20CA-brightgreen)
  ![License](https://img.shields.io/badge/license-MIT-informational)
  ![Built with Rust](https://img.shields.io/badge/built%20with-Rust-orange)
</p>

## What is Krono Control?

Krono Control brings the everyday tools a student needs into one desktop application. It is built with Rust and egui/eframe. It does not require a browser or Node.js runtime, and normal use does not require an internet connection.

## Screenshots

> Add your own screenshots to `docs/assets/` and update the paths below. Recommended format: PNG or WebP. Use short, descriptive, lowercase file names.

| Overview | Attendance |
|---|---|
| ![Main window](docs/assets/screenshots/overview.png) | ![Attendance overview](docs/assets/screenshots/attendance.png) |
| **Main application window** | **Absence totals and remaining allowance** |

| Timetable — today | Weekly timetable |
|---|---|
| ![Today view](docs/assets/screenshots/timetable-today.png) | ![Week view](docs/assets/screenshots/timetable-week.png) |

| Tasks and exams | Notes |
|---|---|
| ![Tasks](docs/assets/screenshots/tasks.png) | ![Notes](docs/assets/screenshots/notes.png) |

| Settings | Template import/export |
|---|---|
| ![Settings](docs/assets/screenshots/settings.png) | ![Templates](docs/assets/screenshots/templates.png) |

## Main features

- Attendance tracking by subject, with totals, percentages, progress indicators and remaining allowance.
- Daily and weekly timetable.
- One-click recording of justified and unjustified absences from today's timetable.
- Assignments and exams with due dates and reminder notifications.
- Sticky-note style notes, formatting, pinning and optional links to tasks.
- Spanish, English and Catalan interface.
- Schedule-template import and export.
- Windows system-tray behaviour, single-instance handling and startup integration.

## Download

Download the installer or portable executable from **[GitHub Releases](https://github.com/SolariuZ-Tech/krono-control/releases)**.

- `krono-control_..._x64-setup.exe` — installer (recommended).
- `Krono-Control-portable.exe` — portable executable, no installation required.

## User documentation

- [English user guide](docs/en/USER_GUIDE.md)
- [Guía de usuario en español](docs/es/GUIA_USUARIO.md)
- [Guia d'usuari en català](docs/ca/GUIA_USUARI.md)

## Development

The project uses Rust 2021.

```bash
git clone https://github.com/SolariuZ-Tech/krono-control.git
cd krono-control
cargo build --release
```

The Windows release executable is generated at `target/release/krono-control.exe`.

To create the Windows installer:

```bash
cargo install cargo-packager --locked
cargo packager --release
```

See [Development guide](docs/en/DEVELOPMENT.md) for more information.

## Data and privacy

Your data is saved locally in `krono_data.json` next to the executable. If that directory is not writable, the application uses `%APPDATA%\com.krono.control` on Windows.

The application saves changes automatically. Back up `krono_data.json` regularly. Do not share this file publicly if it contains personal information.

## License

Krono Control is distributed under the MIT License. See [LICENSE](LICENSE).

## Project links

- [Source code](https://github.com/SolariuZ-Tech/krono-control)
- [Releases and downloads](https://github.com/SolariuZ-Tech/krono-control/releases)
- [Issues and bug reports](https://github.com/SolariuZ-Tech/krono-control/issues)
