# Decisões por atividade

Somente decisões **vigentes**. Uma decisão nova sobre o mesmo tema substitui a anterior; o histórico fica no git.
Decisões sobre como o app funciona ficam em `.specs/project/STATE.md` (AD-NNN).

<!-- Modelo de seção (copie para cada atividade):

## Completar a Etapa 1
Issue #3 · plano: [planos/completar-a-etapa-1.md](planos/completar-a-etapa-1.md) · última atualização: 13/12/2026

- **Ordem das fases:** primeiro commitar o que já existe, depois IDs duplicados, depois conversão de arquivos _(13/12/2026 · Planejamento)_
- **Testes:** cada regra nova ganha teste em `mod testes` antes do PR _(13/12/2026 · Fase 2)_

-->

## Completar a Etapa 1
Issue #1 · plano: [planos/completar-a-etapa-1.md](planos/completar-a-etapa-1.md) · última atualização: 13/12/2026

- **Escopo e fases:** 4 fases — consolidar a base atual, leitura sem travar, preparar pasta nova, converter arquivos soltos _(13/12/2026 · Planejamento)_
- **Listas de valores:** ficam fora desta atividade; entram na atividade do editor e da base de dados, junto com a decisão de como guardá-las em `.app/` _(13/12/2026 · Planejamento)_
- **Próxima atividade:** mudanças externas (vigia de arquivos e desempenho) vem depois desta _(13/12/2026 · Planejamento)_
- **Commits:** a IA faz commit, push e merge sem pedir permissão, em todas as atividades; merge só com CI verde e, quando a fase muda o app, depois do teste manual; para começar uma fase ou atividade nova, a IA pede permissão antes _(25/12/2026 · decidido na atividade Editor de página)_
- **Merge:** PRs das fases são mesclados com commit de merge (sem squash), para o gráfico do git mostrar cada branch saindo da `main` e voltando; os PRs #6 a #8, já mesclados em squash, ficam como estão _(19/12/2026 · Fase 4)_
- **Histórico inicial:** o "first commit" local foi desfeito antes do primeiro push; a `main` começa só com o commit original `8381581` _(13/12/2026 · Fase 1)_

## Partes aninhadas
Issue #45 · plano: [planos/partes-aninhadas.md](planos/partes-aninhadas.md) · última atualização: 26/12/2026

- **Escopo e fases:** 3 fases — parte terciária, navegar entre níveis, excluir parte; fecha o M2 _(26/12/2026 · Planejamento)_

## Kanban da parte
Issue #35 · plano: [planos/kanban-da-parte.md](planos/kanban-da-parte.md) · última atualização: 25/12/2026

- **Escopo e fases:** 4 fases — tarefa vira parte, Kanban da parte, nova tarefa e arrastar cartões, colunas personalizadas; parte terciária e excluir parte ficam para atividades seguintes _(25/12/2026 · Planejamento)_

## Base de dados
Issue #27 · plano: [planos/base-de-dados.md](planos/base-de-dados.md) · última atualização: 25/12/2026

- **Escopo e fases:** 3 fases — grade e edição nas células, nova linha, filtrar/ordenar/buscar _(25/12/2026 · Planejamento)_
- **Seta de ordenação:** uma seta discreta ↕ em cada cabeçalho, para mostrar que ordena; entra junto com a próxima mudança visível do app, sem instalador só para ela _(25/12/2026 · Fase 3)_

## Editor de página
Issue #19 · plano: [planos/editor-de-pagina.md](planos/editor-de-pagina.md) · última atualização: 23/12/2026

- **Escopo e fases:** 3 fases — propriedades (com listas de valores), conteúdo em blocos (com RF-03 de mudanças externas), imagens _(23/12/2026 · Planejamento)_
- **Como abrir uma página:** até existir a base de dados, a tela Página tem uma lista provisória de projetos e páginas _(23/12/2026 · Planejamento)_

## Criar projeto
Issue #17 · plano: [planos/criar-projeto.md](planos/criar-projeto.md) · última atualização: 23/12/2026

- **Ordem das atividades:** criar projeto, depois editor de página, depois base de dados, na ordem escolhida pela IA a pedido do responsável _(23/12/2026 · Planejamento)_
- **Escopo e fases:** uma fase só, numa issue sem sub-issues; inclui atualizar a tabela de funcionalidades do roadmap _(23/12/2026 · Planejamento)_
- **Fechamento:** com uma fase só, a atividade é marcada como resolvida no próprio PR da fase, sem PR separado de fechamento _(23/12/2026 · Fase 1)_

## Refletir mudanças externas
Issue #11 · plano: [planos/refletir-mudancas-externas.md](planos/refletir-mudancas-externas.md) · última atualização: 23/12/2026

- **Escopo e fases:** 2 fases — abrir rápido com 5.000 páginas, depois vigia de arquivos; a medição da fase 1 decide se a fase 2 relê tudo ou só o arquivo alterado _(20/12/2026 · Planejamento)_
- **Editor fora:** RF-03 (página aberta no editor alterada fora do app; CA-05, CA-06) vai para a atividade do editor _(20/12/2026 · Planejamento)_
- **Índice:** sem banco de dados por enquanto; o índice SQLite só entra se a medição mostrar necessidade _(20/12/2026 · Planejamento)_
- **Validação:** editar e renomear fora do app são aceitos pelos testes automáticos (CA-02, CA-04), porque as telas ainda não mostram os campos das páginas; a conferência visual fica para quando as telas existirem _(23/12/2026 · Fase 2)_
