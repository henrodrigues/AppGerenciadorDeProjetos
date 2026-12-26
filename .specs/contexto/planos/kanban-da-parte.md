# Kanban da parte

| Campo | Valor |
|---|---|
| Slug | `kanban-da-parte` |
| Issue pai | #35 |
| Status | em desenvolvimento |
| Criado em | 25/12/2026 |
| Última atualização | 26/12/2026 |
| Pesquisa / spec | `.specs/features/marcar-parte-tarefa/spec.md` e `.specs/features/kanban-da-parte/spec.md` |

## Objetivo

Transformar tarefas em partes e gerir as tarefas de cada parte num Kanban cujas colunas são os valores de status, com tudo gravado nos arquivos das páginas.

## Problemas que esta atividade resolve

- P1 — Uma tarefa que cresceu não pode virar parte; a coluna Tipo está travada desde o M1 (`marcar-parte-tarefa`, AD-046, AD-049).
- P2 — Não há como ver as tarefas de uma parte organizadas por status (`kanban-da-parte` RF-01 a RF-05, AD-048).
- P3 — Não há como criar tarefas dentro de uma parte nem mudar o status arrastando (RF-06, RF-07, AD-029).
- P4 — As colunas do Kanban não podem ser personalizadas por parte (RF-08, Q-041).

## DoD do conjunto

- [ ] `marcar-parte-tarefa` CA-01 a CA-06 e `kanban-da-parte` CA-01 a CA-12 passam (testes automáticos ou conferência no app).
- [ ] CI verde na `main`.
- [ ] Conferido no app: transformar uma tarefa em parte, abrir o Kanban dela, criar tarefas, arrastar entre colunas, personalizar colunas e conferir os arquivos num editor de texto comum.

## Fases

| # | Fase | Sub-issue | Branch | Status | Atualizado |
|---|---|---|---|---|---|
| 1 | Tarefa vira parte | #36 | `feat/36-tarefa-vira-parte` | concluída (PR #40) | 25/12/2026 |
| 2 | Kanban da parte | #37 | `feat/37-kanban-da-parte` | concluída (PR #41) | 25/12/2026 |
| 3 | Nova tarefa e arrastar cartões | #38 | `feat/38-arrastar-e-nova-tarefa` | concluída (PR #42) | 25/12/2026 |
| 4 | Colunas personalizadas | #39 | `feat/39-colunas-personalizadas` | concluída (PR #43) | 26/12/2026 |

### Fase 1 — Tarefa vira parte

- **Objetivo:** destravar a mudança de tarefa isolada para parte, com o arquivo indo para `partes/`.
- **Passos:**
  - [x] Comando que grava `tipo: parte` e move o arquivo de `tarefas/` para `partes/`, sem sobrescrever (AD-049, RN-03)
  - [x] Célula Tipo da grade oferece "virar parte" para tarefas isoladas, com confirmação
  - [x] Painel de propriedades oferece a mesma ação; a página aberta acompanha o caminho novo
  - [x] Seta ↕ nos cabeçalhos da grade (decisão "Seta de ordenação" da atividade Base de dados)
  - [x] Testes e CI verde; conferência no app (25/12/2026: seta ↕, cancelar, virar parte pela grade e pelo painel, parte travada, nome repetido)
- **Pronto quando:** `marcar-parte-tarefa` CA-01 a CA-06 passam.

### Fase 2 — Kanban da parte

- **Objetivo:** ver as tarefas de uma parte em colunas por status.
- **Passos:**
  - [x] Confirmar com o usuário como escolher a parte na aba Kanban (RF-01): seletores + atalho "Abrir Kanban" (AD-050)
  - [x] Seletores de projeto e de parte; atalhos na grade e no painel
  - [x] Colunas "Sem status" + valores da lista, cartões com etiquetas
  - [x] Clique no cartão abre a página
  - [x] Testes e CI verde; conferência no app (25/12/2026: seletores, colunas na ordem da lista, etiquetas do cartão, clique abre a página, Abrir Kanban pela grade e pelo painel, mudança de status reflete no quadro)
- **Pronto quando:** `kanban-da-parte` CA-01 a CA-04 e CA-10 passam.

### Fase 3 — Nova tarefa e arrastar cartões

- **Objetivo:** criar tarefas na parte e mudar o status arrastando.
- **Passos:**
  - [x] Arrastar cartão entre colunas grava o `status` (arrastar nativo do WebView; `dragDropEnabled: false` no Tauri)
  - [x] Botão de nova tarefa cria a página em `tarefas/` ligada à parte, com o status da coluna
  - [x] Valor de status de fora da lista ganha coluna
  - [x] Testes e CI verde; conferência no app (25/12/2026: arrastar entre colunas e para Sem status, nova tarefa com status da coluna, clique sem arrastar abre a página, coluna Pausado vinda de fora)
- **Pronto quando:** `kanban-da-parte` CA-05 a CA-08 passam.

### Fase 4 — Colunas personalizadas

- **Objetivo:** cada parte com suas colunas.
- **Passos:**
  - [x] Resposta de Q-041: cada parte escolhe e ordena seus valores de status (AD-051)
  - [x] `colunas` gravável no arquivo da parte (só em partes)
  - [x] Quadro usa as colunas da parte; status fora delas ganha coluna no fim
  - [x] Painel "Colunas": incluir, tirar (só vazias), mudar a ordem, criar valor novo, voltar ao padrão
  - [x] Testes e CI verde; conferência no app (26/12/2026: colunas da parte e extras no fim, voltar ao padrão, tirar só vazia, reordenar gravado no arquivo, coluna nova Revisão na lista, outra parte com o padrão)
- **Pronto quando:** `kanban-da-parte` CA-09, CA-11 e CA-12 passam.

## Propostas em aberto

- O app só relê `.app/listas.yaml` quando alguma página muda: editar a lista fora do app não aparece na hora (visto no teste da fase 4, 26/12/2026). Proposta: a vigia também observar `.app/listas.yaml`.
- Impedir um valor de status chamado "Sem status", que se confunde com a coluna dos cartões sem status (visto no teste da fase 4).
