# Développer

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
