# Krono Control — Guia de desenvolupament

[Torna al README](../../README.ca.md) · [English](../en/DEVELOPMENT.md) · [Español](../es/DESARROLLO.md)

## 1. Descripció del projecte

Krono Control és una aplicació d'escriptori desenvolupada amb Rust 2021. El `Cargo.toml` del repositori identifica egui/eframe com a framework d'interfície, serde/serde_json per a la serialització i chrono per a dates i hores. Les dependències específiques de Windows proporcionen integració amb la safata del sistema, notificacions i inici automàtic.

Aquesta guia documenta el flux públic de compilació. No pressuposa mòduls interns ni APIs que no estiguin documentats.

## 2. Requisits

- Git.
- Toolchain de Rust i Cargo, instal·lats mitjançant [rustup](https://rustup.rs/).
- Un entorn de desenvolupament d'escriptori compatible.
- A Linux poden caldre biblioteques natives addicionals per al sistema de finestres.

## 3. Clonar el repositori

```bash
git clone https://github.com/SolariuZ-Tech/krono-control.git
cd krono-control
```

## 4. Compilar i executar

Comprova que el projecte compila:

```bash
cargo check
```

Executa l'aplicació en mode desenvolupament:

```bash
cargo run
```

Genera una compilació optimitzada:

```bash
cargo build --release
```

El camí documentat de l'executable a Windows és:

```text
target/release/krono-control.exe
```

## 5. Crear l'instal·lador de Windows

Instal·la `cargo-packager`:

```bash
cargo install cargo-packager --locked
```

Genera el paquet:

```bash
cargo packager --release
```

La configuració d'empaquetatge de `Cargo.toml` defineix `dist/` com a carpeta de sortida i NSIS com a format de l'instal·lador.

## 6. Dependències i tecnologies

El manifest actual inclou, entre d'altres:

| Dependència | Ús |
|---|---|
| `egui`, `eframe` | Interfície d'escriptori |
| `egui_extras` | Components addicionals d'egui |
| `serde`, `serde_json` | Serialització de dades |
| `chrono` | Dates i hores |
| `uuid` | Generació d'UUID |
| `dirs` | Directoris específics de cada plataforma |
| `rfd` | Diàlegs natius de fitxers |
| `image` | Compatibilitat amb imatges PNG |
| `tray-icon` (Windows) | Safata del sistema |
| `notify-rust` (Windows) | Notificacions d'escriptori |
| `auto-launch` (Windows) | Integració amb l'inici |
| `winresource` (compilació Windows) | Metadades de recursos de Windows |

L'aplicació no és un frontend web i no necessita Node.js per compilar-se.

## 7. Flux recomanat de contribució

1. Crea una branca per al teu canvi.
2. Inspecciona els fitxers font rellevants abans d'editar-los.
3. Mantén els textos visibles coherents en català, castellà i anglès.
4. Conserva la compatibilitat amb les dades existents quan canviïs camps serialitzats.
5. Executa `cargo fmt` i `cargo check`.
6. Genera una compilació release i prova manualment el flux modificat.
7. Comprova el desament, el tancament i la nova obertura de l'aplicació.
8. Actualitza la documentació i les captures quan canviï el comportament visible.
9. Obre una pull request explicant el canvi i les proves realitzades.

Exemple:

```bash
git switch -c feature/descripcio-breu
cargo fmt
cargo check
cargo build --release
```

## 8. Dades d'usuari i proves segures

L'aplicació desa les dades a `krono_data.json`, al costat de l'executable. A Windows, si no es pot escriure en aquesta ubicació, utilitza `%APPDATA%\com.krono.control`.

Abans de provar importacions, canvis de dades o migracions:
- Fes una còpia de seguretat de qualsevol `krono_data.json` real.
- Sempre que sigui possible, utilitza una còpia de prova separada de l'aplicació i les seves dades.
- No pugis mai dades personals ni còpies de seguretat reals.

L'exportació de plantilles inclou configuració, assignatures i horari, però no faltes, tasques ni notes. Importar una plantilla substitueix les dades actuals que representa.

## 9. Git i higiene del repositori

Mantén `.gitignore` versionat perquè tots els col·laboradors comparteixin les mateixes regles. Revisa el fitxer existent abans de modificar-lo. Algunes entrades habituals per a fitxers locals o generats són:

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

No ignoris `Cargo.toml` ni `Cargo.lock` sense un motiu concret. Si Git ja segueix un fitxer, afegir-lo a `.gitignore` no farà que deixi de seguir-lo:

```bash
git rm --cached ruta/al/fitxer
```

## 10. Llicència

El repositori inclou una llicència MIT. Llegeix el fitxer `LICENSE` i conserva els avisos de copyright i permís requerits quan redistribueixis còpies o parts substancials.

## 11. Llista de comprovació abans de publicar

- [ ] `cargo fmt` executat.
- [ ] `cargo check` correcte.
- [ ] Compilació release correcta per al destí previst.
- [ ] Fluxos modificats provats manualment.
- [ ] Desament i càrrega provats.
- [ ] Compatibilitat amb dades existents revisada.
- [ ] Textos visibles actualitzats en EN/ES/CA.
- [ ] Guia i captures actualitzades.
- [ ] No s'hi han inclòs secrets, dades personals ni fitxers generats.

## 12. Publicar una versió

1. Puja `version` als **dos** llocs de `Cargo.toml`.
2. Executa `cargo test` i després `cargo packager --release` (compila abans d’empaquetar).
3. Crea a GitHub una release amb el tag `vX.Y.Z`; la descripció es mostra als usuaris en actualitzar.
4. Puja `dist/krono-control_X.Y.Z_x64-setup.exe`. L’actualitzador necessita un fitxer acabat en `-setup.exe`.
