# Krono Control — Development guide

[Back to README](../../README.md) · [Español](../es/DESARROLLO.md) · [Català](../ca/DESENVOLUPAMENT.md)

## 1. Project overview

Krono Control is a Rust 2021 desktop application. The repository's `Cargo.toml` identifies egui/eframe as the UI framework, with serde/serde_json for serialization and chrono for date/time functionality. Windows-specific dependencies provide system-tray, notification and startup integration.

This guide documents the public build workflow. It does not claim undocumented internal module boundaries or APIs.

## 2. Requirements

- Git.
- Rust toolchain and Cargo, installed with [rustup](https://rustup.rs/).
- A supported desktop development environment.
- On Linux, additional native system libraries may be required by the windowing stack.

## 3. Clone the repository

```bash
git clone https://github.com/SolariuZ-Tech/krono-control.git
cd krono-control
```

## 4. Build and run

Check that the project compiles:

```bash
cargo check
```

Run the application in development mode:

```bash
cargo run
```

Build an optimized release:

```bash
cargo build --release
```

The documented Windows executable path is:

```text
target/release/krono-control.exe
```

## 5. Create the Windows installer

Install `cargo-packager`:

```bash
cargo install cargo-packager --locked
```

Build the package:

```bash
cargo packager --release
```

The package configuration in `Cargo.toml` specifies the `dist/` output directory and NSIS installer format.

## 6. Dependencies and technologies

The current manifest lists, among others:

| Dependency | Purpose |
|---|---|
| `egui`, `eframe` | Desktop user interface |
| `egui_extras` | Additional egui components |
| `serde`, `serde_json` | Data serialization |
| `chrono` | Date and time |
| `uuid` | UUID generation |
| `dirs` | Platform-specific directories |
| `rfd` | Native file dialogs |
| `image` | PNG image support |
| `tray-icon` (Windows) | System tray |
| `notify-rust` (Windows) | Desktop notifications |
| `auto-launch` (Windows) | Startup integration |
| `winresource` (Windows build) | Windows resource metadata |

The application is not a web frontend and does not require Node.js to build.

## 7. Suggested contribution workflow

1. Create a branch for your change.
2. Inspect the relevant source files before editing.
3. Keep user-facing text consistent across Spanish, English and Catalan.
4. Preserve compatibility with existing user data when changing serialized fields.
5. Run `cargo fmt` and `cargo check`.
6. Build a release and test the changed workflow manually.
7. Test saving, closing and reopening the application.
8. Update the user documentation and screenshots when visible behaviour changes.
9. Open a pull request describing the change and how it was tested.

Example:

```bash
git switch -c feature/short-description
cargo fmt
cargo check
cargo build --release
```

## 8. User data and safe testing

The application stores data in `krono_data.json` beside the executable. On Windows, if that location cannot be written to, it uses `%APPDATA%\com.krono.control`.

Before testing import operations, data changes or migrations:
- Back up any real `krono_data.json`.
- Prefer a separate test copy of the application and its data.
- Never commit personal data or real user backups.

Template export includes settings, subjects and timetable, but not attendance, tasks or notes. Importing a template replaces the current data represented by that template.

## 9. Git and repository hygiene

Keep `.gitignore` committed so contributors share the same ignore rules. Review the existing file before changing it. Common generated/local entries include:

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

Do not ignore `Cargo.toml` or `Cargo.lock` without a specific reason. If a file is already tracked, adding it to `.gitignore` will not untrack it:

```bash
git rm --cached path/to/file
```

## 10. License

The repository includes an MIT license. Read the repository's `LICENSE` file and preserve the required copyright and permission notice when redistributing copies or substantial portions.

## 11. Pre-release checklist

- [ ] `cargo fmt` completed.
- [ ] `cargo check` passes.
- [ ] Release build succeeds for the intended target.
- [ ] Changed workflows manually tested.
- [ ] Save/load behaviour tested.
- [ ] Existing user data compatibility considered.
- [ ] EN/ES/CA user-facing text updated.
- [ ] User guide and screenshots updated.
- [ ] No secrets, personal data or build artifacts committed.

## 12. Publishing a release

1. Raise `version` in **both** places in `Cargo.toml`.
2. Run `cargo test`, then `cargo packager --release` (it compiles first).
3. Create a GitHub release tagged `vX.Y.Z`; its description is shown to users after updating.
4. Upload `dist/krono-control_X.Y.Z_x64-setup.exe`. The updater needs a file ending in `-setup.exe`.
