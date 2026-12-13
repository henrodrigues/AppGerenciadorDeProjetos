# Convenções observadas no código

## Idioma

- Nomes de domínio, funções, tipos, classes CSS e comentários em **português**: `ler_workspace`, `interpretar_pagina`, `TipoPagina` (`src-tauri/src/workspace.rs:11`, `:75`, `:111`); `BaseDados`, `rotulo`, `escolherPasta` (`src/App.tsx:11-40`); `.topo`, `.lateral`, `.vazio` (`src/styles.css`).
- Identificadores sem acento (`primaria`, `Pagina`, `Visao`), texto visível com acento ("Página", "Visão") — `src/types.ts:4`, `src/App.tsx:15`.
- Código gerado pelos modelos do Tauri/Vite mantém comentários em inglês (`vite.config.ts:11-29`, `src-tauri/Cargo.toml:8-13`).

## Rust

- Módulo por assunto (`workspace.rs`), exposto à interface por funções finas em `lib.rs` (`src-tauri/src/lib.rs:5-9`).
- Erros devolvidos como `Result<_, String>` com mensagem em português pronta para a tela (`src-tauri/src/workspace.rs:78`, `:119`).
- Comentários de documentação `///` e `//!` em toda função pública (`src-tauri/src/workspace.rs:1-3`, `:73-74`).
- Regras decididas pelo responsável ficam em funções próprias, com o AD no comentário (ex.: `titulo_da_pagina`, `src-tauri/src/workspace.rs:160-170`), para facilitar mudanças (AD-032).
- Testes no mesmo arquivo, em `mod testes` (`src-tauri/src/workspace.rs:173`).

## TypeScript / React

- Componentes de função, um por arquivo, exportação `default`, nome em PascalCase (`src/views/*.tsx`).
- TypeScript estrito, sem variáveis ou parâmetros não usados (`tsconfig.json:18-21`).
- Estilo único global com variáveis CSS; sem CSS por componente (`src/styles.css:2-14`).
- Tipos espelham o frontmatter e citam a especificação (`src/types.ts:1-2`).

## Formatação e lint

Não há configuração de ESLint, Prettier ou `rustfmt.toml` no repositório (`git ls-files`).

## Commits

Só existe um commit, `8381581 Estrutura inicial do Teia: Tauri 2 + React, especificação e roadmap`: frase descritiva em português (`git log`). Enquanto Q-028 não for respondida, vale o padrão de `.specs/FLUXO_DE_TRABALHO.md` §5: frase descritiva em português, no imperativo, sem ponto final, até 72 caracteres. [PENDENTE: Q-028]
