# Etapas de construção

> **Histórico.** A especificação oficial agora fica em [`.specs/`](../.specs/) (decisão AD-017, 2026-12-12). Este arquivo é mantido como registro da versão original e não é mais atualizado.

A ordem começa pelo que não aparece na tela (arquivos e índice), porque todas as visualizações dependem disso. Cada etapa termina com algo utilizável.

## Etapa 1 — Fundação
- [x] Projeto Tauri 2 + React + TypeScript
- [x] Listar as páginas `.md` de `projetos/` e ler o cabeçalho (`workspace.rs`)
- [x] Escolher e abrir uma pasta como workspace (diálogo de pasta)
- [x] Interpretar o frontmatter (YAML) no modelo `Pagina`
- [ ] Índice SQLite em `.app/` (descartável, reconstruído ao abrir)
- [ ] Vigia de arquivos (`notify`) atualizando o índice

## Etapa 2 — Páginas
- [ ] Criar projeto (gera `_projeto.md` com `id` ULID)
- [ ] Editor em blocos salvando em Markdown
- [ ] Painel de propriedades

## Etapa 3 — Base de dados
- [ ] Tabela estilo Notion na página primária
- [ ] Etiquetas coloridas, filtros, ordenação, busca, botão Nova

## Etapa 4 — Partes e Kanban
- [ ] Marcar página como parte / tarefa
- [ ] Kanban por parte com colunas personalizadas
- [ ] Criar parte terciária a partir de um cartão

## Etapa 5 — Teia
- [ ] Visualização única com todos os projetos (sigma.js)
- [ ] Cartão do nó selecionado com atalhos para página e Kanban

## Etapa 6 — Arquivos
- [ ] Pasta criada automaticamente quando a página vira parte
- [ ] Nomenclatura automática (parte + tarefa)
- [ ] Importar arquivos existentes

## Etapa 7 — Sincronização
- [ ] Commit e envio automáticos para o git (páginas)
- [ ] Mídia em `arquivos/` sincronizada com um drive

## Em aberto
- Onde e como os objetivos entram no app
- Regra completa de nomenclatura
- Lista final de propriedades e colunas padrão do Kanban
- Página em duas partes ou dois projetos
- Ferramentas da base de dados para as tarefas isoladas
- Serviço de drive para a mídia
