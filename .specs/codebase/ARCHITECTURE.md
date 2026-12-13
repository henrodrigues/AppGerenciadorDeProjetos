# Arquitetura

## Camadas

O app tem duas camadas que conversam por comandos do Tauri:

| Camada | Pasta | Responsabilidade |
|---|---|---|
| Núcleo (Rust) | `src-tauri/` | Acesso ao disco: percorrer o workspace, ler e interpretar páginas |
| Interface (React) | `src/` | Navegação, telas e estado em memória do workspace aberto |

Ponto de entrada do núcleo: `src-tauri/src/main.rs:4-6` → `teia_lib::run()` em `src-tauri/src/lib.rs:12-19`, que registra os plugins `opener` e `dialog` e o comando `ler_workspace`.
Ponto de entrada da interface: `src/main.tsx` monta `<App />` (`src/App.tsx:22`). Sem workspace aberto, o App mostra a tela inicial (`src/views/Inicio.tsx`, `src/App.tsx:74-80`).

## Fluxo de dados atual (abrir workspace)

```mermaid
sequenceDiagram
    actor U as Usuário
    participant UI as App.tsx
    participant D as plugin dialog
    participant C as comando ler_workspace (lib.rs)
    participant W as workspace.rs
    participant FS as Disco (projetos/*.md)
    U->>UI: na tela inicial, clica "Abrir pasta…" ou no último workspace
    UI->>D: open({ directory: true })
    D-->>UI: caminho da pasta
    UI->>C: invoke("ler_workspace", { raiz })
    C->>W: ler_workspace(raiz)
    W->>FS: percorre projetos/ (ignora ocultos)
    FS-->>W: texto de cada .md
    W-->>C: Workspace { paginas, avisos }
    C-->>UI: JSON
    UI->>UI: guarda em estado + localStorage
```

Fontes: `src/App.tsx:28-43`, `src-tauri/src/lib.rs:5-9`, `src-tauri/src/workspace.rs:75-106`.

- Cada `.md` vira uma `Pagina` (`src-tauri/src/workspace.rs:110-135`) ou um `Aviso` com o motivo (`src-tauri/src/workspace.rs:98-101`).
- O modelo é duplicado à mão: `Pagina` em Rust (`src-tauri/src/workspace.rs:36-58`) e em TypeScript (`src/types.ts:6-25`).
- O último workspace aberto fica no `localStorage` da WebView, na chave `teia.ultimoWorkspace` (`src/App.tsx:20`, `:26`, `:33`). Ele só é mostrado na tela inicial; o app não o reabre sozinho (AD-027).
- As telas Teia, Base de dados, Kanban, Página e Arquivos ainda não recebem dados; são textos fixos (`src/views/*.tsx`).

## Autenticação e permissões

Não há autenticação: o app é de uso pessoal, num computador só (`docs/ESPECIFICACAO.md:7`). As permissões da janela vêm das capacidades do Tauri: `core:default`, `opener:default`, `dialog:default` (`src-tauri/capabilities/default.json:6-10`).

## Arquitetura-alvo (planejada, não implementada)

Segundo `docs/ESPECIFICACAO.md:85-104`: índice SQLite em `.app/` reconstruído ao abrir, vigia de arquivos atualizando o índice, sincronização das páginas com git e da mídia com um drive.
