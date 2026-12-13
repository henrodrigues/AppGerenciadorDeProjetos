# Stack

Estado em 2026-12-12. Inclui mudanças ainda não commitadas da Etapa 1 (marcadas com *).

## Aplicativo

| Camada | Tecnologia | Versão | Fonte |
|---|---|---|---|
| Casca de desktop | Tauri | 2 | `src-tauri/Cargo.toml:21`, `package.json:20` |
| Núcleo | Rust, edição 2024 | — | `src-tauri/Cargo.toml:6` |
| Interface | React + React DOM | ^19.1.0 | `package.json:16-17` |
| Linguagem da interface | TypeScript (modo `strict`) | ~6.0.3 | `package.json:24`, `tsconfig.json:18` |
| Empacotador da interface | Vite + @vitejs/plugin-react | ^8.0.16 / ^6.0.2 | `package.json:23-25` |
| Motor de renderização | WebView2 (Windows) | já vem no Windows 10/11 | `README.md:17` |

## Bibliotecas do núcleo (Rust)

| Crate | Uso | Fonte |
|---|---|---|
| `tauri-plugin-opener` 2 | abrir links/arquivos no sistema | `src-tauri/Cargo.toml:22` |
| `tauri-plugin-dialog` 2 * | diálogo "Abrir pasta" | `src-tauri/Cargo.toml:23` |
| `serde`, `serde_json` 1 | serialização para a interface | `src-tauri/Cargo.toml:24-25` |
| `walkdir` 2 | percorrer `projetos/` | `src-tauri/Cargo.toml:26` |
| `serde_yaml` 0.9 * | ler o frontmatter YAML | `src-tauri/Cargo.toml:27` |

## Bibliotecas da interface

`@tauri-apps/api` ^2, `@tauri-apps/plugin-opener` ^2, `@tauri-apps/plugin-dialog` ^2.9.0 * (`package.json:13-15`).

## Planejadas (ainda não instaladas)

sigma.js (teia), dnd-kit (Kanban), TipTap ou BlockNote (editor), SQLite (índice), crate `notify` (vigia de arquivos), `git2` (versionamento) — `docs/ESPECIFICACAO.md:93-104`, `README.md:11`.

## Banco, hospedagem e serviços

- **Banco de dados:** nenhum em uso. Os arquivos `.md` são a fonte da verdade; SQLite está planejado apenas como índice descartável (`docs/ESPECIFICACAO.md:11`, `docs/ESPECIFICACAO.md:91`).
- **Hospedagem:** não se aplica; app local de desktop (`docs/ESPECIFICACAO.md:7`).
- **CI:** GitHub Actions em `windows-latest` (`.github/workflows/ci.yml:9-10`).
- **Plataformas-alvo:** o empacotamento está configurado para todos os alvos (`src-tauri/tauri.conf.json:28`), mas README e CI tratam só de Windows (`README.md:15`, `.github/workflows/ci.yml:10`). Decidido: só Windows (AD-020).
