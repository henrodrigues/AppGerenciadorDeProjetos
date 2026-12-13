# Teia

App de desktop pessoal para gerir projetos como partes interligadas: **teia**, **base de dados**, **Kanban por parte** e **biblioteca de arquivos**. Abre uma pasta como workspace, igual ao VS Code, e as páginas são arquivos Markdown que continuam editáveis fora do app.

- Especificação oficial: pasta [`.specs/`](.specs/) — visão em [PROJECT.md](.specs/project/PROJECT.md), marcos em [ROADMAP.md](.specs/project/ROADMAP.md), decisões em [STATE.md](.specs/project/STATE.md) e perguntas em aberto em [PERGUNTAS.md](.specs/PERGUNTAS.md)
- Fluxo de trabalho: [.specs/FLUXO_DE_TRABALHO.md](.specs/FLUXO_DE_TRABALHO.md) — issues, branches e o contexto que a IA mantém em [.specs/contexto/](.specs/contexto/)
- Histórico: [docs/ESPECIFICACAO.md](docs/ESPECIFICACAO.md) e [docs/ROADMAP.md](docs/ROADMAP.md), a especificação original

## Tecnologia

Tauri 2 (Rust) · React + TypeScript · Vite. Mais adiante: sigma.js (teia), dnd-kit (Kanban), TipTap ou BlockNote (editor), SQLite (índice), `notify` (vigia de arquivos), `git2` (versionamento).

## Como rodar no Windows

1. Instale os pré-requisitos do Tauri: [Microsoft C++ Build Tools](https://visualstudio.microsoft.com/visual-cpp-build-tools/) (com "Desenvolvimento para desktop com C++"), [Rust](https://rustup.rs) e [Node.js LTS](https://nodejs.org). O WebView2 já vem no Windows 10/11.
2. Na pasta do projeto:
   ```
   npm install
   npm run tauri dev
   ```
3. Para gerar o instalador: `npm run tauri build` (sai em `src-tauri/target/release/bundle/`).

## Estrutura

```
src/                 interface (React)
  views/             Teia, BaseDados, Kanban, Pagina, Arquivos
  types.ts           modelo de dados das páginas
src-tauri/           núcleo em Rust
  src/workspace.rs   leitura das páginas do workspace (com testes)
.specs/              especificação oficial (spec-driven) e fluxo de trabalho
CLAUDE.md            instruções para a IA
docs/                especificação original (histórico)
```

## Testes

```
cd src-tauri && cargo test
```
