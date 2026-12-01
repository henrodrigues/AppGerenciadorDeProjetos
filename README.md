# Teia

App de desktop pessoal para gerir projetos como partes interligadas: **teia**, **base de dados**, **Kanban por parte** e **biblioteca de arquivos**. Abre uma pasta como workspace, igual ao VS Code, e as páginas são arquivos Markdown que continuam editáveis fora do app.

- Especificação: [docs/ESPECIFICACAO.md](docs/ESPECIFICACAO.md) (versão viva: [documento no Claude](https://claude.ai/artifact/Ctg1P13XagcxBKCAGsb8FY))
- Telas de referência: [canvas de design](https://claude.ai/artifact/P7EgzrqQmYy88cyaRUmZfu)
- Etapas de construção: [docs/ROADMAP.md](docs/ROADMAP.md)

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
docs/                especificação e roadmap
```

## Testes

```
cd src-tauri && cargo test
```
