<p align="center">
  <img src="docs/assets/krono-logo.png" alt="Krono Control" width="110">
</p>

<h1 align="center">Krono Control</h1>

<p align="center"><strong>Sàpigues exactament quantes faltes et queden.</strong><br>Faltes, horari, tasques, exàmens i notes en una sola aplicació d’escriptori.</p>

<p align="center">
  <a href="https://github.com/SolariuZ-Tech/krono-control/releases/latest"><img alt="Descarregar" src="https://img.shields.io/badge/⬇_Descarregar_per_a_Windows-60a5fa?style=for-the-badge"></a>
</p>

<p align="center">
  <img alt="Windows" src="https://img.shields.io/badge/Windows-x64-blue">
  <img alt="Rust" src="https://img.shields.io/badge/Rust-egui-orange">
  <img alt="MIT" src="https://img.shields.io/badge/license-MIT-informational">
</p>

<p align="center"><a href="README.md">English</a> · <a href="README.es.md">Español</a> · <a href="README.ca.md">Català</a></p>

<p align="center"><img src="docs/assets/screenshots/ca/overview.png" alt="Krono Control" width="900"></p>

## Per què Krono Control?

Deixa de comptar faltes de memòria i de buscar dates entre xats i llibretes.

| | |
|---|---|
| 📊 **Faltes** | Percentatge, barra de progrés i hores que et queden per mòdul |
| 📅 **Calendari** | Cada falta al seu dia, per mesos i anys |
| 🕐 **Horari** | Apunta una falta amb un clic |
| ✅ **Tasques i exàmens** | Compte enrere i avisos a Windows |
| 🗒️ **Notes** | Post-its de colors que pots fixar i vincular |
| 🔄 **Actualitzacions** | Instal·la versions noves des de l’app |

## Una ullada

### Calendari de faltes

Fes clic en un dia marcat per veure’l, editar-lo o esborrar-lo. Blau és justificada i verd, injustificada.

<p align="center"><img src="docs/assets/screenshots/ca/attendance.png" alt="Calendari de faltes" width="850"></p>

### Avui

Les teves classes, quant falta per a cadascuna i botons d’un clic.

<p align="center"><img src="docs/assets/screenshots/ca/timetable-today.png" alt="Avui" width="850"></p>

### Setmana

La setmana sencera, amb un color per mòdul.

<p align="center"><img src="docs/assets/screenshots/ca/timetable-week.png" alt="Setmana" width="850"></p>

### Tasques i exàmens

Què has d’entregar i quant de temps queda.

<p align="center"><img src="docs/assets/screenshots/ca/tasks.png" alt="Tasques i exàmens" width="850"></p>

### Notes

Idees i recordatoris ordenats per mòdul.

<p align="center"><img src="docs/assets/screenshots/ca/notes.png" alt="Notes" width="850"></p>

### Ajustos

Mòduls, límit, idioma i plantilles per compartir.

<p align="center"><img src="docs/assets/screenshots/ca/settings.png" alt="Ajustos" width="850"></p>

## Instal·lació

1. Obre l’[última release](https://github.com/SolariuZ-Tech/krono-control/releases/latest).
2. Descarrega `krono-control_X.Y.Z_x64-setup.exe` i executa’l.

Les versions següents s’instal·len des d’**Ajustos → Cercar actualitzacions**. Si tens la 1.2.0 o una anterior, instal·la la nova a mà una vegada.

## Les teves dades

Tot es desa al teu ordinador, a `krono_data.json`. No cal cap compte. L’app només es connecta a GitHub per buscar actualitzacions i les seves novetats.

## Documentació

- [Guia d’usuari](docs/ca/GUIA_USUARI.md)
- [Guia de desenvolupament](docs/ca/DESENVOLUPAMENT.md)

## Compilar des del codi

```bash
git clone https://github.com/SolariuZ-Tech/krono-control.git
cd krono-control
cargo packager --release
```

Calen Rust i `cargo install cargo-packager --locked`. L’instal·lador es crea a `dist/`.

---

Llicència MIT. [LICENSE](LICENSE) · [Releases](https://github.com/SolariuZ-Tech/krono-control/releases) · [Issues](https://github.com/SolariuZ-Tech/krono-control/issues)