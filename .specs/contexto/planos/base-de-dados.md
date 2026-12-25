# Base de dados

| Campo | Valor |
|---|---|
| Slug | `base-de-dados` |
| Issue pai | #27 |
| Status | em desenvolvimento |
| Criado em | 25/12/2026 |
| Última atualização | 25/12/2026 |
| Pesquisa / spec | `.specs/features/base-de-dados/spec.md` |

## Objetivo

Ver e gerir as partes e as tarefas isoladas de cada projeto numa grade no estilo do Notion, editável nas células, com tudo gravado nos arquivos das páginas.

## Problemas que esta atividade resolve

- P1 — Não há como ver as páginas de um projeto organizadas em linhas e colunas (`base-de-dados` RF-01 a RF-03, RF-08).
- P2 — Editar propriedades exige abrir página por página (RF-09, RN-03, RN-05).
- P3 — Não há como criar tarefas isoladas e partes pelo app (RF-07, AD-037, AD-046).
- P4 — Não há como filtrar, ordenar nem buscar as páginas de um projeto (RF-04 a RF-06, RN-04).

## DoD do conjunto

- [ ] `base-de-dados` CA-01 a CA-15 passam (testes automáticos ou conferência no app).
- [ ] CI verde na `main`.
- [ ] Conferido no app: abrir a base de um projeto, editar células, criar tarefa e parte, filtrar, ordenar, buscar e abrir os arquivos num editor de texto comum.

## Fases

| # | Fase | Sub-issue | Branch | Status | Atualizado |
|---|---|---|---|---|---|
| 1 | Grade e edição nas células | #28 | `feat/28-grade-da-base` | concluída (PR #31) | 25/12/2026 |
| 2 | Nova linha | #29 | `feat/29-nova-linha` | concluída (PR #32) | 25/12/2026 |
| 3 | Filtrar, ordenar e buscar | #30 | `feat/30-filtrar-ordenar-buscar` | concluída (PR #33) | 25/12/2026 |

### Fase 1 — Grade e edição nas células

- **Objetivo:** mostrar a base de um projeto na aba Base de dados e editar as propriedades nas células.
- **Passos:**
  - [x] Seletor de projeto na aba Base de dados (AD-047)
  - [x] Grade: uma linha por página filha direta da primária; colunas = título + `propriedades` da primária (AD-043)
  - [x] Etiquetas coloridas para `status`, `prioridade` e `tags`
  - [x] Edição nas células, reaproveitando `gravar_propriedade` e `renomear_pagina`; `id` e `tipo` só leitura (AD-004, AD-046)
  - [x] Clicar no título (botão ↗ ou ◆ ao lado) abre a página na aba Página
  - [x] Testes e CI verde; conferência no app (25/12/2026: projeto escolhido, status, valor novo, prazo, tags, renomear, tipo travado, abrir página e projeto vazio; regras em `src/base/grade.test.ts`)
- **Pronto quando:** CA-01, 02, 03, 08, 09, 10, 12, 13 e 15 passam.

### Fase 2 — Nova linha

- **Objetivo:** criar tarefas isoladas e partes pela grade.
- **Passos:**
  - [x] Botão de nova linha pergunta "tarefa ou parte" (AD-037, AD-046)
  - [x] Comando que cria o arquivo em `tarefas/` ou `partes/` com `id`, `tipo`, `pai`, `projeto` e `criado`; título "Sem título" (repetido ganha número), já em edição na célula
  - [x] Testes e CI verde; conferência no app (25/12/2026: tarefa e parte criadas nas pastas certas, cabeçalho ligado à primária, "Sem título 2", status editado na linha nova)
- **Pronto quando:** CA-07 e CA-14 passam.

### Fase 3 — Filtrar, ordenar e buscar

- **Objetivo:** encontrar linhas rápido sem mexer nos arquivos.
- **Passos:**
  - [x] Filtro por valor de propriedade (status, prioridade e tags; somam-se; opção "sem valor")
  - [x] Ordenar por coluna (crescente e decrescente; clique no cabeçalho; vazios no fim)
  - [x] Busca no título e nos valores das propriedades (AD-028; sem acentos nem maiúsculas)
  - [x] Testes e CI verde; conferência no app (25/12/2026: filtro por status e "sem valor", busca sem acento e por prazo, ordem por prazo ▲/▼/normal, troca de projeto limpa os filtros. As datas dos arquivos mudaram por edições nas células feitas no mesmo teste; filtros, ordem e busca não gravam nada, CA-11 coberto em `src/base/grade.test.ts`)
- **Pronto quando:** CA-04, 05, 06 e 11 passam.

## Propostas em aberto

Nenhuma.
