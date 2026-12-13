# Estrutura de pastas

## Repositório

```
.github/workflows/ci.yml   CI no Windows: build, cargo test e instalador
.specs/                    especificação oficial (AD-017)
docs/                      histórico: especificação e roadmap originais
index.html                 página que carrega a interface
src/                       interface (React + TypeScript)
  main.tsx                 monta o App
  App.tsx                  topo, navegação lateral e troca de telas
  types.ts                 modelo de dados (Pagina, Aviso, Workspace, Visao)
  styles.css               tema escuro único, variáveis CSS
  views/                   uma tela por arquivo: Inicio, Teia, BaseDados, Kanban, Pagina, Arquivos
src-tauri/                 núcleo (Rust)
  Cargo.toml               dependências Rust
  tauri.conf.json          janela, build e empacotamento
  capabilities/default.json permissões da janela
  icons/                   ícones do instalador
  src/main.rs              ponto de entrada do executável
  src/lib.rs               comandos expostos à interface
  src/workspace.rs         leitura do workspace + testes
```

Fonte: `git ls-files` e `README.md:24-33`.

## Onde fica cada coisa

| Preciso de… | Onde |
|---|---|
| Nova tela | `src/views/<Nome>.tsx` + entrada em `NAV` (`src/App.tsx:11-17`) e no tipo `Visao` (`src/types.ts:39`) |
| Novo acesso ao disco | função em `src-tauri/src/*.rs` + `#[tauri::command]` em `src-tauri/src/lib.rs` |
| Nova permissão do Tauri | `src-tauri/capabilities/default.json` |
| Cores e estilos | `src/styles.css:2-14` (variáveis) |
| Testes | módulo `testes` no próprio arquivo Rust (`src-tauri/src/workspace.rs:173`) |

## Estrutura do workspace do usuário (dados, não código)

Definida em `docs/ESPECIFICACAO.md:68-79`:

```
MeuWorkspace/
├── .app/          configurações + índice
├── projetos/<projeto>/_projeto.md, partes/, tarefas/
└── arquivos/<projeto>/<parte>/
```

Hoje o código só lê `projetos/` (`src-tauri/src/workspace.rs:76-79`).
