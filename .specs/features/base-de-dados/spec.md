# Base de dados

## Contexto
A página primária de cada projeto mostra, em linhas e colunas no estilo do Notion, as partes e as tarefas isoladas do projeto (`docs/ESPECIFICACAO.md:38`). Cada linha é uma página (`docs/ESPECIFICACAO.md:15`). O roadmap prevê etiquetas coloridas, filtros, ordenação e busca (`docs/ROADMAP.md:19-20`). Como a página primária não tem Kanban (`docs/ESPECIFICACAO.md:26`), tarefas isoladas e partes nascem por um botão de nova linha na própria base (AD-037); tarefas das partes nascem no Kanban, no M2 (AD-029).

Status: planejada.

## Usuários envolvidos
Usuário único.

## Requisitos funcionais
- RF-01 — Na página primária, o sistema deve mostrar uma grade com uma linha por página filha direta do projeto (partes secundárias e tarefas isoladas).
- RF-02 — As colunas são o título e as propriedades escolhidas no painel de criação do projeto (AD-036).
- RF-03 — Valores de `status`, `prioridade` e `tags` devem aparecer como etiquetas coloridas (`docs/ROADMAP.md:20`).
- RF-04 — O sistema deve permitir filtrar as linhas pelos valores das propriedades.
- RF-05 — O sistema deve permitir ordenar as linhas por qualquer coluna.
- RF-06 — O sistema deve permitir buscar linhas por texto no título e nos valores das propriedades (AD-028).
- RF-07 — Um botão de nova linha deve criar uma página filha da primária, perguntando se é tarefa ou parte (AD-037). [PENDENTE: Q-037]
- RF-08 — Clicar no título de uma linha deve abrir a página no editor.
- RF-09 — Todas as propriedades devem ser editáveis direto na célula (AD-011), menos o `id` (AD-004).
  > Suposição: no M1, a coluna `tipo` também fica bloqueada até o M2 (recomendação de Q-037). [PENDENTE: Q-037]

## Regras de negócio
- RN-01 — Só aparecem páginas cujo `pai` é a página primária (`docs/ESPECIFICACAO.md:18-20`, `:38`).
- RN-02 — Base de dados e Kanban mostram os mesmos dados; mudar um valor num lugar muda no outro (`docs/ESPECIFICACAO.md:42`).
- RN-03 — Toda alteração feita pela base de dados é gravada no arquivo da página (AD-002).
- RN-04 — Filtros, ordenação e busca não alteram os arquivos.
- RN-05 — Editar o título numa célula segue a mesma regra do editor: renomeia o arquivo (AD-025).

## Critérios de aceite
- CA-01 (RF-01, RN-01) — Dado um projeto com 2 partes secundárias, 3 tarefas isoladas e 4 tarefas dentro das partes, quando a página primária é aberta, então a grade mostra 5 linhas.
- CA-02 (RF-02) — Dada a grade de um projeto, quando é exibida, então tem a coluna de título e uma coluna para cada propriedade escolhida no painel de criação.
- CA-03 (RF-03) — Dada uma tarefa com `prioridade: Alta` e `tags: [roteiro]`, quando aparece na grade, então "Alta" e "roteiro" aparecem como etiquetas coloridas.
- CA-04 (RF-04) — Dada a grade, quando o usuário filtra `status` = "Em andamento", então só aparecem linhas com esse status.
- CA-05 (RF-05) — Dada a grade, quando o usuário ordena por `prazo`, então as linhas ficam em ordem crescente de prazo e, ao ordenar de novo, em ordem decrescente.
- CA-06 (RF-06) — Dadas as tarefas "Roteiro" (sem tags) e "Gravação" (com `tags: [roteiro]`) e uma terceira cujo texto, mas não o título nem as propriedades, contém "roteiro", quando o usuário busca "roteiro", então aparecem só "Roteiro" e "Gravação".
- CA-07 (RF-07) — Dada a grade, quando o usuário clica no botão de nova linha e escolhe "tarefa", então surge uma linha nova e um arquivo em `tarefas/` com `tipo: tarefa`, `pai` e `projeto` apontando para a primária.
- CA-14 (RF-07) — Dada a grade, quando o usuário clica no botão de nova linha e escolhe "parte", então surge uma linha nova e um arquivo em `partes/` com `tipo: parte`.
- CA-08 (RF-08) — Dada a grade, quando o usuário clica no título de uma linha, então a página abre no editor.
- CA-09 (RF-09, RN-03) — Dada a grade, quando o usuário muda `status` direto na célula, então o novo valor aparece na grade e no cabeçalho do arquivo da página.
- CA-10 (RF-09) — Dada a grade, quando o usuário tenta editar o `id` de uma linha, então o campo não permite edição.
- CA-15 (RF-09) — Dada uma tarefa na grade, quando o usuário tenta mudar `tipo` no M1, então o campo não permite edição. [PENDENTE: Q-037]
- CA-11 (RN-04) — Dada a grade filtrada e ordenada, quando o usuário fecha e reabre o workspace, então nenhum arquivo de página foi modificado.
- CA-12 (RN-02) — Dada uma tarefa isolada cujo `status` foi mudado pela grade, quando a página é aberta no editor, então o painel de propriedades mostra o novo `status`.
- CA-13 (RN-05) — Dada a linha "Revisar roteiro", quando o usuário muda o título na célula, então o arquivo da página é renomeado e o `id` continua o mesmo.

## Fora do escopo
- Kanban e o botão de nova tarefa dentro dele (M2, AD-029).
- Transformar linha em parte (M2).
- Base de dados nas partes (só a página primária tem base de dados, `docs/ESPECIFICACAO.md:26`).

## Pendências
- [PENDENTE: Q-037] Tipo da nova linha e coluna `tipo` no M1.
