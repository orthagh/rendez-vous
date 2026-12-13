# Rendez-vous

Agenda de bureau pour Windows : tes agendas Google (pro, perso, partagés)
réunis dans une seule fenêtre, des rappels qu'on ne rate pas et un bouton
« Rejoindre » pour les visios. Sans mails, sans abonnement.

Inspiré de [GNOME Calendar](https://apps.gnome.org/Calendar/).

> **État : M1 (lecture).** Comptes Google connectés et synchronisés, vues
> Jour, Semaine, Mois et Agenda. Création d'événements et rappels : jalons
> suivants, voir la [feuille de route](docs/ARCHITECTURE.md#feuille-de-route).
>
> Avant la première connexion, crée ton client OAuth Google :
> [docs/GOOGLE.md](docs/GOOGLE.md).

## Stack

| Couche      | Choix                                                                                               |
| ----------- | --------------------------------------------------------------------------------------------------- |
| Application | [Tauri 2](https://tauri.app) (WebView2), installeur NSIS / MSI                                      |
| Cœur        | Rust 2024 : domaine + ports (architecture hexagonale), `jiff` pour les dates                        |
| Cache local | SQLite (`rusqlite`, migrations par `user_version`)                                                  |
| Interface   | Svelte 5 + TypeScript, Vite                                                                         |
| Qualité     | clippy (pedantic), rustfmt, Biome, svelte-check, Vitest, Playwright                                 |
| Sécurité    | CodeQL, cargo-deny, OSV-Scanner, gitleaks, zizmor, Dependency Review, OpenSSF Scorecard, Dependabot |
| Livraison   | release-please (Conventional Commits), tauri-action, SBOM CycloneDX, attestations de provenance     |

## Développer

Prérequis : Rust (version figée par `rust-toolchain.toml`), Node 26, pnpm
(`packageManager` dans `package.json`), WebView2 et les Build Tools MSVC.

```powershell
pnpm install          # installe aussi les hooks Git (lefthook)
pnpm dev              # interface seule dans le navigateur, données de démo
pnpm tauri dev        # application complète
```

Vérifications (les mêmes que la CI) :

```powershell
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo deny check
pnpm lint; pnpm check; pnpm test; pnpm test:e2e
```

Installeur local : `pnpm tauri build` (fichiers dans `target/release/bundle/`).

## Arborescence

```
crates/rdv-core              domaine, ports, rappels, détection des visios, sync
crates/rdv-store-sqlite      adaptateur : cache local SQLite
crates/rdv-provider-google   adaptateur : Google Calendar API v3
src-tauri/                   application Tauri (assemblage + commandes)
src/                         interface Svelte
e2e/                         tests Playwright
```

## Licence

[GPL-3.0-or-later](LICENSE).
