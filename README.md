<p align="center">
  <img src="docs/assets/krono-logo.png" alt="Krono Control" width="110">
</p>

<h1 align="center">Krono Control</h1>

<p align="center"><strong>Know exactly how many classes you can still miss.</strong><br>Absences, timetable, assignments, exams and notes in one desktop app.</p>

<p align="center">
  <a href="https://github.com/SolariuZ-Tech/krono-control/releases/latest"><img alt="Download" src="https://img.shields.io/badge/⬇_Download_for_Windows-60a5fa?style=for-the-badge"></a>
</p>

<p align="center">
  <img alt="Windows" src="https://img.shields.io/badge/Windows-x64-blue">
  <img alt="Rust" src="https://img.shields.io/badge/Rust-egui-orange">
  <img alt="MIT" src="https://img.shields.io/badge/license-MIT-informational">
</p>

<p align="center"><a href="README.md">English</a> · <a href="README.es.md">Español</a> · <a href="README.ca.md">Català</a></p>

<p align="center"><img src="docs/assets/screenshots/en/overview.png" alt="Krono Control" width="900"></p>

## Why Krono Control?

Stop counting absences in your head and chasing deadlines across chats and notebooks.

| | |
|---|---|
| 📊 **Absences** | Percentage, progress bar and remaining hours per subject |
| 📅 **Calendar** | Every absence on its day, grouped by month and year |
| 🕐 **Timetable** | Record an absence in one click |
| ✅ **Tasks & exams** | Countdown and Windows reminders |
| 🗒️ **Notes** | Coloured sticky notes you can pin and link |
| 🔄 **Updates** | Install new versions from inside the app |

## A quick tour

### Absence calendar

Click a marked day to see, edit or delete it. Blue means excused, green means unexcused.

<p align="center"><img src="docs/assets/screenshots/en/attendance.png" alt="Absence calendar" width="850"></p>

### Today

Your classes, how long until each one starts, and one-click buttons.

<p align="center"><img src="docs/assets/screenshots/en/timetable-today.png" alt="Today" width="850"></p>

### Week

The whole week, colour-coded by subject.

<p align="center"><img src="docs/assets/screenshots/en/timetable-week.png" alt="Week" width="850"></p>

### Tasks and exams

What is due and how much time is left.

<p align="center"><img src="docs/assets/screenshots/en/tasks.png" alt="Tasks and exams" width="850"></p>

### Notes

Ideas and reminders, organised by subject.

<p align="center"><img src="docs/assets/screenshots/en/notes.png" alt="Notes" width="850"></p>

### Settings

Subjects, limit, language and shareable presets.

<p align="center"><img src="docs/assets/screenshots/en/settings.png" alt="Settings" width="850"></p>

## Install

1. Open the [latest release](https://github.com/SolariuZ-Tech/krono-control/releases/latest).
2. Download `krono-control_X.Y.Z_x64-setup.exe` and run it.

Later versions can be installed from **Settings → Check for updates**. If you have 1.2.0 or older, install the new version by hand once.

## Your data

Everything is saved locally in `krono_data.json`. No account is needed. The app only goes online to check GitHub for updates and release notes.

## Documentation

- [User guide](docs/en/USER_GUIDE.md)
- [Development guide](docs/en/DEVELOPMENT.md)

## Build from source

```bash
git clone https://github.com/SolariuZ-Tech/krono-control.git
cd krono-control
cargo packager --release
```

Requires Rust and `cargo install cargo-packager --locked`. The installer is created in `dist/`.

---

MIT License. [LICENSE](LICENSE) · [Releases](https://github.com/SolariuZ-Tech/krono-control/releases) · [Issues](https://github.com/SolariuZ-Tech/krono-control/issues)