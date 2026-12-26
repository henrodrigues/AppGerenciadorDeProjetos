# Parte aninhada

## Contexto
Parte terciária só nasce dentro do Kanban de uma parte secundária, e assim por diante, sem limite de profundidade (`docs/ESPECIFICACAO.md:24-28`). Cada nó liga só no nó de onde nasceu (`docs/ESPECIFICACAO.md:31`). Uma tarefa de parte vira parte pelo cartão do Kanban, pelas mesmas regras de `marcar-parte-tarefa` (AD-049): o arquivo vai para `partes/` e o `pai` continua sendo a parte de cima (AD-054).

Status: em desenvolvimento (atividade "Partes aninhadas", #45).

## Usuários envolvidos
Usuário único.

## Requisitos funcionais
- RF-01 — No Kanban de uma parte, o cartão de uma tarefa deve oferecer "virar parte", com confirmação.
- RF-02 — No painel de propriedades, uma tarefa cujo `pai` é uma parte deve oferecer a mesma ação.
- RF-03 — Ao confirmar, o sistema grava `tipo: parte` e move o arquivo para `partes/` do projeto; o `pai` continua sendo a parte de cima (AD-054).
- RF-04 — O cartão de uma subparte mostra ◆ e o atalho "Abrir Kanban".
- RF-05 — O seletor de parte da aba Kanban mostra a hierarquia, com cada subparte logo abaixo da parte de cima e o caminho no nome ("Montagem › Cortes").
- RF-06 — O topo do Kanban mostra o caminho da parte (projeto › parte › subparte); clicar num nível abre o Kanban dele.

## Regras de negócio
- RN-01 — Não há limite de profundidade (`docs/ESPECIFICACAO.md:28`).
- RN-02 — Parte não volta a ser tarefa (`docs/ESPECIFICACAO.md:30`).
- RN-03 — Se já existir uma parte com o mesmo nome em `partes/`, nada muda e o app explica o motivo.
- RN-04 — A base de dados continua mostrando só as filhas diretas da página primária (`base-de-dados` RN-01).

## Critérios de aceite
- CA-01 (RF-01, RF-03) — Dado o cartão "Cortar cenas" no Kanban de "Montagem", quando o usuário escolhe "virar parte" e confirma, então o arquivo passa a estar em `partes/` com `tipo: parte` e `pai` = id de "Montagem".
- CA-02 (RF-04) — Depois do CA-01, o cartão continua no Kanban de "Montagem", na mesma coluna, com ◆.
- CA-03 (RN-01) — Dado o Kanban de "Cortar cenas", quando o usuário cria uma tarefa nele, então a tarefa tem `pai` = id de "Cortar cenas".
- CA-04 (RF-02) — Dada uma tarefa de "Montagem" aberta na aba Página, quando ela vira parte pelo painel, então o painel mostra o tipo Parte.
- CA-05 (RF-05) — Dadas as partes "Montagem" e "Trilha" e a subparte "Cortar cenas" de "Montagem", quando o seletor de parte é aberto, então a ordem é "Montagem", "Montagem › Cortar cenas", "Trilha".
- CA-06 (RF-06) — Dado o Kanban de "Cortar cenas", quando o usuário clica em "Montagem" no caminho do topo, então abre o Kanban de "Montagem".
- CA-07 (RF-04) — Dado o cartão da subparte "Cortar cenas" no Kanban de "Montagem", quando o usuário clica em "Abrir Kanban", então abre o Kanban de "Cortar cenas".
