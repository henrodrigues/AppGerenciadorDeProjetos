# Criar projeto

## Contexto
Todo projeto nasce de uma página primária, que fica no centro da teia e guarda a base de dados do projeto (`docs/ESPECIFICACAO.md:15`, `:26`). O usuário cria uma nova base de dados por um botão "Criar novo", que abre um painel de perguntas (AD-029). O app cria, nomeia e organiza os arquivos sozinho (`docs/ESPECIFICACAO.md:7`).

Criar uma nova base de dados é criar um novo projeto, já que cada projeto tem uma única base (AD-035).

Status: em desenvolvimento (atividade "Criar projeto", #17).

## Usuários envolvidos
Usuário único.

## Requisitos funcionais
- RF-01 — O sistema deve oferecer um botão "Criar novo" que abre um painel de perguntas para criar uma nova base de dados (AD-029).
- RF-02 — O painel deve pedir o nome do projeto e quais propriedades aparecem como colunas da base (AD-036). A escolha fica no campo `propriedades` da página primária; `status`, `prioridade`, `prazo` e `tags` vêm marcadas, `criado` não (AD-043).
- RF-03 — Ao concluir o painel, o sistema deve criar a pasta do projeto dentro de `projetos/`, com a página primária `_projeto.md` e as subpastas `partes/` e `tarefas/` (`docs/ESPECIFICACAO.md:71-75`).
- RF-04 — A página primária deve nascer com `id` único, `tipo: primaria` e a data de criação (`docs/ESPECIFICACAO.md:48-61`). O título da primária é o nome da pasta do projeto (AD-033).
- RF-05 — A pasta do projeto recebe o nome informado, exato, sem os caracteres proibidos no Windows (AD-033); se já existir, ganha o sufixo `-2`, `-3`… (AD-014).
- RF-06 — O projeto criado deve aparecer imediatamente nas telas, sem reabrir o workspace.
- RF-07 — Se a pasta de projetos não existir no workspace, o sistema deve perguntar se pode criá-la antes de continuar (AD-012).

## Regras de negócio
- RN-01 — O `id` gerado é único no workspace e nunca muda (AD-004).
- RN-02 — O nome não pode ser vazio.
- RN-03 — Cancelar o painel não cria nada no disco.
- RN-04 — A página primária não tem `pai` nem precisa de `projeto` (AD-024).

## Critérios de aceite
- CA-01 (RF-01) — Dado um workspace aberto, quando o usuário clica em "Criar novo", então abre o painel de perguntas.
- CA-02 (RF-02) — Dado o painel aberto, quando o usuário o percorre, então ele pede o nome e mostra as propriedades disponíveis para escolher as colunas da base.
- CA-03 (RF-03) — Dado o painel preenchido com "Vídeo institucional", quando o usuário conclui, então surgem em `projetos/` a pasta do projeto, `_projeto.md`, `partes/` e `tarefas/`.
- CA-04 (RF-04, RN-04) — Dado o projeto recém-criado, quando `_projeto.md` é aberto num editor de texto, então o cabeçalho tem `id`, `tipo: primaria` e `criado` com a data de hoje, e não tem `pai` nem `projeto`.
- CA-05 (RF-05) — Dado o nome "Vídeo institucional", quando o projeto é criado, então a pasta se chama `Vídeo institucional` e o título da primária é "Vídeo institucional".
- CA-06 (RF-05) — Dado um projeto `Vídeo institucional` existente, quando o usuário cria outro "Vídeo institucional", então a nova pasta se chama `Vídeo institucional-2`.
- CA-12 (RF-05) — Dado o nome "Roteiro: versão 2", quando o projeto é criado, então a pasta se chama `Roteiro versão 2`, sem o `:`.
- CA-07 (RF-06) — Dado um workspace aberto, quando um projeto é criado, então ele aparece nas telas sem reabrir o workspace.
- CA-08 (RF-07) — Dado um workspace cuja pasta `projetos/` foi apagada, quando o usuário conclui o painel, então o app pergunta se pode criá-la; se o usuário recusar, nada é criado.
- CA-09 (RN-01) — Dados dois projetos criados em sequência, quando seus cabeçalhos são comparados, então os `id` são diferentes.
- CA-10 (RN-02) — Dado o painel aberto, quando o usuário tenta concluir com o nome vazio, então nada é criado e o painel pede um nome.
- CA-13 (RF-02) — Dado o painel com `status` e `prazo` marcados, quando o usuário conclui, então o cabeçalho de `_projeto.md` tem `propriedades: [status, prazo]`.
- CA-11 (RN-03) — Dado o painel parcialmente preenchido, quando o usuário cancela, então nada é criado no disco.

## Fora do escopo
- Renomear e excluir projeto.
- Pasta do projeto em `arquivos/`: no M1 só recebe as imagens do editor (AD-034); o resto é M4.
- Modelos de projeto.

## Pendências
Nenhuma.
