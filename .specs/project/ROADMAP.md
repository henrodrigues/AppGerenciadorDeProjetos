# Roadmap

> M1 confirmado como etapas 1 a 3 (AD-009). Os marcos seguintes seguem a ordem de `docs/ROADMAP.md` e ainda podem mudar (AD-032). Tarefas isoladas e partes nascem por um botão de nova linha na base (AD-037); imagens do editor já usam `arquivos/<projeto>/` no M1 (AD-034).

## Marcos

| Marco | Entrega | Etapas de `docs/ROADMAP.md` |
|---|---|---|
| **M1 — Projetos em base de dados** | Abrir um workspace, criar projetos pelo painel "Criar novo", escrever páginas e organizá-las na base de dados | 1, 2, 3 |
| M2 — Partes e Kanban | Transformar páginas em partes, cada uma com seu Kanban | 4 |
| M3 — Teia | Ver todos os projetos e suas ligações | 5 |
| M4 — Arquivos | Pasta de mídia por parte, nomes automáticos, importação | 6 |
| M5 — Sincronização | Páginas no git, mídia num drive | 7 |

Por que o M1 vai até a base de dados: ler e criar páginas sozinho não organiza nada; a base de dados é a primeira visualização que permite gerir um projeto.

## Funcionalidades

Status: `existente` (pronto e commitado), `parcial` (em andamento ou sem commit), `planejada`.

### M1

| Slug | Descrição | Depende de | Status |
|---|---|---|---|
| [abrir-workspace](../features/abrir-workspace/spec.md) | Tela inicial; escolher uma pasta como workspace e preparar a estrutura | — | existente (PRs #6 e #8) |
| [leitura-de-paginas](../features/leitura-de-paginas/spec.md) | Encontrar as páginas, ler suas propriedades e converter arquivos soltos | abrir-workspace | existente (listas de valores no PR #23) |
| [mudancas-externas](../features/mudancas-externas/spec.md) | Refletir mudanças feitas fora do app; abrir rápido | leitura-de-paginas | existente (PRs #14, #15 e #24) |
| [criar-projeto](../features/criar-projeto/spec.md) | Botão "Criar novo" com painel de perguntas cria projeto e página primária | leitura-de-paginas | existente (PR #18) |
| [editor-de-pagina](../features/editor-de-pagina/spec.md) | Editar conteúdo em blocos e propriedades | leitura-de-paginas | existente (PRs #23 a #25) |
| [base-de-dados](../features/base-de-dados/spec.md) | Grade de partes e tarefas isoladas do projeto, na aba Base de dados (AD-047) | criar-projeto, editor-de-pagina | existente (PRs #31 a #33) |

O M1 está completo e o Kanban da parte (M2) funciona; Teia e Arquivos ainda são textos fixos (`src/views/*.tsx`). Tabela atualizada em 25/12/2026.

### M2 — Partes e Kanban

| Slug | Descrição | Depende de | Status |
|---|---|---|---|
| [marcar-parte-tarefa](../features/marcar-parte-tarefa/spec.md) | Tarefa isolada vira parte; o arquivo vai para `partes/` (AD-049) | base-de-dados | existente (PR #40) |
| [kanban-da-parte](../features/kanban-da-parte/spec.md) | Kanban por parte; colunas = valores de status (AD-048), escolhidos e ordenados por parte (AD-051); botão de nova tarefa (AD-029) | marcar-parte-tarefa | existente (PRs #41 a #43) |
| [parte-aninhada](../features/parte-aninhada/spec.md) | Criar parte terciária (e seguintes) a partir de um cartão (`docs/ESPECIFICACAO.md:28`, AD-054) e navegar entre os níveis | kanban-da-parte | em desenvolvimento (#45) |
| [excluir-parte](../features/excluir-parte/spec.md) | Excluir parte; o que está dentro sobe um nível (AD-052) e o arquivo vai para a Lixeira (AD-053) | kanban-da-parte | em desenvolvimento (#45) |

### M3 — Teia

| Slug | Descrição | Depende de | Status |
|---|---|---|---|
| visao-teia | Vista única com todos os projetos; cada nó liga só ao nó de origem (`docs/ESPECIFICACAO.md:31`, `:40`) | marcar-parte-tarefa | planejada |
| cartao-do-no | Cartão do nó selecionado com atalhos para página e Kanban (`docs/ROADMAP.md:29`) | visao-teia | planejada |

### M4 — Arquivos

| Slug | Descrição | Depende de | Status |
|---|---|---|---|
| pasta-da-parte | Pasta criada quando a página vira parte (`docs/ESPECIFICACAO.md:78`) | marcar-parte-tarefa | planejada |
| nomenclatura-automatica | Nome do arquivo = parte atual + nome da tarefa (`docs/ESPECIFICACAO.md:81`), com título exato no nome (AD-033) | pasta-da-parte | planejada |
| importar-arquivos | Copiar e renomear arquivos existentes (`docs/ESPECIFICACAO.md:83`) | nomenclatura-automatica | planejada |

### M5 — Sincronização

| Slug | Descrição | Depende de | Status |
|---|---|---|---|
| sincronizacao-git | Commit e envio automáticos após alguns minutos sem edição (`docs/ESPECIFICACAO.md:89`) [PENDENTE: Q-026] | editor-de-pagina | planejada |
| sincronizacao-midia | Mídia de `arquivos/` numa pasta sincronizada pelo cliente do drive (AD-031) | pasta-da-parte | planejada |

## Sem marco definido

- Página em duas partes ou dois projetos: uma ligação principal e atalhos nas demais (AD-030); marco a definir.
- Objetivos no app (`docs/ROADMAP.md:41`). [PENDENTE: Q-023]
