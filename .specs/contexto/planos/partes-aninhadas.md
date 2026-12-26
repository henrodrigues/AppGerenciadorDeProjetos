# Partes aninhadas

| Campo | Valor |
|---|---|
| Slug | `partes-aninhadas` |
| Issue pai | #45 |
| Status | em desenvolvimento |
| Criado em | 26/12/2026 |
| Última atualização | 26/12/2026 |
| Pesquisa / spec | `.specs/features/parte-aninhada/spec.md` e `.specs/features/excluir-parte/spec.md` |

## Objetivo

Criar partes dentro de partes, sem limite de profundidade, navegar entre os níveis no Kanban e excluir partes sem perder o que está dentro.

## Problemas que esta atividade resolve

- P1 — Uma tarefa de parte que cresceu não pode virar parte (`parte-aninhada` RF-01 a RF-04, AD-054).
- P2 — Com partes em vários níveis, não há como ver a hierarquia nem subir de nível no Kanban (RF-05, RF-06).
- P3 — Não há como excluir uma parte (`excluir-parte`, AD-052, AD-053).

## DoD do conjunto

- [ ] `parte-aninhada` CA-01 a CA-07 e `excluir-parte` CA-01 a CA-05 passam (testes automáticos ou conferência no app).
- [ ] CI verde na `main`.
- [ ] Conferido no app: criar uma subparte e uma sub-subparte, navegar pelo seletor e pelo caminho, excluir uma parte, conferir os arquivos num editor de texto comum e a Lixeira.

## Fases

| # | Fase | Sub-issue | Branch | Status | Atualizado |
|---|---|---|---|---|---|
| 1 | Parte terciária | #46 | `feat/46-parte-terciaria` | concluída (PR #49) | 26/12/2026 |
| 2 | Navegar entre níveis | #47 | `feat/47-navegar-niveis` | concluída (PR #50) | 26/12/2026 |
| 3 | Excluir parte | #48 | — | não iniciada | — |

### Fase 1 — Parte terciária

- **Objetivo:** tarefa de uma parte vira parte, em qualquer nível.
- **Passos:**
  - [x] `virar_parte` aceita tarefa cujo `pai` é uma parte do mesmo projeto (AD-054)
  - [x] Cartão do Kanban oferece "virar parte", com confirmação; o painel da página também
  - [x] Cartão de subparte com ◆ e atalho "Abrir Kanban"
  - [x] Testes e CI verde; conferência no app
- **Pronto quando:** `parte-aninhada` CA-01 a CA-04 e CA-07 passam.

### Fase 2 — Navegar entre níveis

- **Objetivo:** ver e percorrer a hierarquia de partes no Kanban.
- **Passos:**
  - [x] Seletor de parte em ordem de árvore, com o caminho no nome
  - [x] Caminho clicável no topo do Kanban
  - [x] Testes e CI verde; conferência no app
- **Pronto quando:** `parte-aninhada` CA-05 e CA-06 passam.

### Fase 3 — Excluir parte

- **Objetivo:** excluir uma parte sem perder o que está dentro.
- **Passos:**
  - [ ] Comando que sobe as filhas diretas um nível e manda o arquivo para a Lixeira (AD-052, AD-053)
  - [ ] Ação "Excluir parte" no painel da página, com confirmação que conta o que sobe
  - [ ] Testes e CI verde; conferência no app
- **Pronto quando:** `excluir-parte` CA-01 a CA-05 passam.

## Propostas em aberto

- Vindas da atividade "Kanban da parte": a vigia também observar `.app/listas.yaml`; impedir um valor de status chamado "Sem status".
