# Kanban da parte

## Contexto
Toda parte tem seu Kanban (`docs/ESPECIFICACAO.md:29`), no estilo da visualização "Por status" do Notion (`docs/ESPECIFICACAO.md:39`). Base de dados e Kanban leem as mesmas páginas (`docs/ESPECIFICACAO.md:42`). As colunas começam com os valores da lista de status, e a coluna de um cartão é o próprio `status` da tarefa (AD-048), no lugar da propriedade `coluna` prevista em `docs/ESPECIFICACAO.md:55`. Nova tarefa de uma parte nasce de um botão no Kanban (AD-029).

Status: existente (atividade "Kanban da parte", #35, PRs #41 a #43).

## Usuários envolvidos
Usuário único.

## Requisitos funcionais
- RF-01 — A aba Kanban deve mostrar o Kanban de uma parte, escolhida por um seletor de projeto (o mesmo da Base de dados) e um seletor de parte (AD-050).
- RF-09 — Linhas de parte na grade e o painel da página de uma parte devem ter o atalho "Abrir Kanban" (AD-050).
- RF-02 — Os cartões são as páginas cujo `pai` é a parte.
- RF-03 — As colunas são "Sem status" e depois as colunas da parte (`colunas: [...]`, AD-051) ou, se a parte não tiver o campo, os valores da lista de status na ordem de `.app/listas.yaml` (AD-045, AD-048).
- RF-04 — O cartão mostra o título e, como etiquetas, prioridade, prazo e tags.
- RF-05 — Clicar no cartão abre a página no editor.
- RF-06 — Arrastar um cartão para outra coluna grava o novo `status` no arquivo da página.
- RF-07 — Um botão de nova tarefa cria uma página em `tarefas/` com `tipo: tarefa`, `pai` = a parte, `projeto` = o projeto da parte e o `status` da coluna (AD-029).
- RF-08 — Um painel "Colunas" no Kanban permite escolher quais valores de status viram colunas da parte, mudar a ordem, criar uma coluna com um valor novo e voltar ao padrão; tudo gravado em `colunas: [...]` no arquivo da parte (AD-051).

## Regras de negócio
- RN-01 — Kanban e base de dados mostram os mesmos dados: mudar o status num lugar muda no outro (`docs/ESPECIFICACAO.md:42`).
- RN-02 — Toda mudança feita pelo Kanban é gravada no arquivo da página (AD-002).
- RN-03 — Valor de status fora da lista, vindo de fora do app, entra na lista (AD-039) e ganha coluna.
- RN-04 — A página primária não tem Kanban (`docs/ESPECIFICACAO.md:26`).
- RN-05 — Nenhum cartão some: status fora das colunas da parte ganha uma coluna no fim. Por isso, coluna com cartões não pode ser tirada (AD-051).
- RN-06 — Coluna criada com valor novo inclui o valor na lista de status (AD-010, AD-051).

## Critérios de aceite
- CA-01 (RF-01, RF-02) — Dada a parte "Montagem" com 3 tarefas e uma tarefa isolada no mesmo projeto, quando o Kanban de "Montagem" é aberto, então mostra 3 cartões.
- CA-02 (RF-03) — Dada a lista de status [A fazer, Em andamento, Feito], quando o Kanban é aberto, então as colunas são "Sem status", "A fazer", "Em andamento" e "Feito", nessa ordem, e cada cartão está na coluna do seu status.
- CA-03 (RF-04) — Dada uma tarefa com `prioridade: Alta` e `tags: [roteiro]`, quando aparece no Kanban, então o cartão mostra "Alta" e "roteiro" como etiquetas.
- CA-04 (RF-05) — Dado um cartão, quando o usuário clica nele, então a página abre no editor.
- CA-10 (RF-09) — Dada a linha da parte "Montagem" na grade, quando o usuário clica em "Abrir Kanban", então a aba Kanban abre com o projeto e a parte "Montagem" escolhidos.
- CA-05 (RF-06, RN-02) — Dado o cartão "Cortar cenas" em "A fazer", quando é arrastado para "Em andamento", então o arquivo passa a ter `status: Em andamento`.
- CA-06 (RN-01) — Depois do CA-05, quando a base de dados é aberta, então a linha mostra o status "Em andamento" (se a tarefa for isolada) ou o painel da página mostra o novo status.
- CA-07 (RF-07) — Dado o Kanban de "Montagem", quando o usuário cria uma tarefa na coluna "A fazer", então surge um arquivo em `tarefas/` com `pai` = id de "Montagem" e `status: A fazer`, e o cartão aparece nessa coluna.
- CA-08 (RN-03) — Dada uma tarefa da parte com `status: Pausado` gravado fora do app, quando o Kanban é aberto, então existe uma coluna "Pausado" com esse cartão.
- CA-09 (RF-08, AD-051) — Dada a parte "Montagem" sem o campo `colunas`, quando o usuário tira "Cancelado" vazia e põe "Feito" antes de "Em andamento" no painel Colunas, então o arquivo de "Montagem" passa a ter `colunas: [A fazer, Feito, Em andamento]` e o quadro mostra as colunas nessa ordem.
- CA-11 (RN-05) — Dada a parte com `colunas: [A fazer]` e um cartão com `status: Feito`, quando o Kanban é aberto, então "Feito" aparece como coluna no fim, com o cartão.
- CA-12 (RN-06) — Dado o painel Colunas, quando o usuário cria a coluna "Revisão", então ela aparece no quadro e "Revisão" entra na lista de status.
