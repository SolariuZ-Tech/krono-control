# Krono Control

> Aplicació d'escriptori per a estudiants: gestiona faltes, horaris, tasques, exàmens i notes sense connexió i amb les dades desades al teu ordinador.

<p align="center">
  <img src="docs/assets/krono-logo.png" alt="Logotip de Krono Control" width="160">
</p>

<p align="center">
  [English](README.md) · [Español](README.es.md) · [Català](README.ca.md)
</p>

<p align="center">
  ![Plataforma](https://img.shields.io/badge/plataforma-Windows-blue)
  ![Idiomes](https://img.shields.io/badge/idiomes-EN%20%7C%20ES%20%7C%20CA-brightgreen)
  ![Llicència](https://img.shields.io/badge/llicència-MIT-informational)
  ![Rust](https://img.shields.io/badge/desenvolupat%20amb-Rust-orange)
</p>

## Què és Krono Control?

Krono Control reuneix en una aplicació d'escriptori les eines habituals d'organització acadèmica. Està desenvolupat amb Rust i egui/eframe. No necessita navegador ni Node.js i el funcionament habitual no requereix connexió a internet.

## Captures de pantalla

> Afegeix les teves captures a `docs/assets/` i actualitza els camins següents. Es recomana PNG o WebP i noms curts, descriptius i en minúscules.

| Vista general | Control de faltes |
|---|---|
| ![Finestra principal](docs/assets/screenshots/overview.png) | ![Resum de faltes](docs/assets/screenshots/attendance.png) |
| **Finestra principal** | **Totals d'absències i marge disponible** |

| Horari d'avui | Horari setmanal |
|---|---|
| ![Vista d'avui](docs/assets/screenshots/timetable-today.png) | ![Vista setmanal](docs/assets/screenshots/timetable-week.png) |

| Tasques i exàmens | Notes |
|---|---|
| ![Tasques](docs/assets/screenshots/tasks.png) | ![Notes](docs/assets/screenshots/notes.png) |

| Configuració | Importació i exportació de plantilles |
|---|---|
| ![Configuració](docs/assets/screenshots/settings.png) | ![Plantilles](docs/assets/screenshots/templates.png) |

## Funcions principals

- Control de faltes per assignatura, amb totals, percentatges, indicadors i marge restant.
- Horari diari i setmanal.
- Registre amb un clic de faltes justificades i no justificades des de l'horari d'avui.
- Tasques i exàmens amb dates límit i notificacions.
- Notes tipus post-it, format de text, notes fixades i vincles opcionals amb tasques.
- Interfície en català, castellà i anglès.
- Importació i exportació de plantilles d'horari.
- Safata del sistema, instància única i integració amb l'inici de Windows.

## Descarregar

Descarrega l'instal·lador o l'executable portable des de **[GitHub Releases](https://github.com/SolariuZ-Tech/krono-control/releases)**.

- `krono-control_..._x64-setup.exe` — instal·lador (recomanat).
- `Krono-Control-portable.exe` — executable portable, sense instal·lació.

## Documentació d'usuari

- [User guide in English](docs/en/USER_GUIDE.md)
- [Guía de usuario en español](docs/es/GUIA_USUARIO.md)
- [Guia d'usuari en català](docs/ca/GUIA_USUARI.md)

## Desenvolupament

El projecte utilitza Rust 2021.

```bash
git clone https://github.com/SolariuZ-Tech/krono-control.git
cd krono-control
cargo build --release
```

A Windows, l'executable release es genera a `target/release/krono-control.exe`.

Per crear l'instal·lador de Windows:

```bash
cargo install cargo-packager --locked
cargo packager --release
```

Consulta la [guia de desenvolupament](docs/ca/DESENVOLUPAMENT.md).

## Dades i privacitat

Les dades es desen localment a `krono_data.json`, al costat de l'executable. Si aquesta carpeta no permet escriure-hi, l'aplicació utilitza `%APPDATA%\com.krono.control` a Windows.

Els canvis es desen automàticament. Fes còpies de seguretat periòdiques de `krono_data.json`. No comparteixis públicament aquest fitxer si conté informació personal.

## Llicència

Krono Control es distribueix sota la llicència MIT. Consulta [LICENSE](LICENSE).

## Enllaços del projecte

- [Codi font](https://github.com/SolariuZ-Tech/krono-control)
- [Versions i descàrregues](https://github.com/SolariuZ-Tech/krono-control/releases)
- [Incidències i errors](https://github.com/SolariuZ-Tech/krono-control/issues)
