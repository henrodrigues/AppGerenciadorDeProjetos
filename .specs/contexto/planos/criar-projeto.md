# Criar projeto

| Campo | Valor |
|---|---|
| Slug | `criar-projeto` |
| Issue pai | #17 |
| Status | em desenvolvimento |
| Criado em | 23/12/2026 |
| Última atualização | 23/12/2026 |
| Pesquisa / spec | `.specs/features/criar-projeto/spec.md` |

## Objetivo

Criar um projeto inteiro pelo app: o botão "Criar novo" abre um painel que pede o nome e as colunas da base, e o app cria a pasta do projeto, a página primária e as subpastas.

## Problemas que esta atividade resolve

- P1 — Hoje um projeto só nasce criando pastas e arquivos fora do app (`criar-projeto` RF-01 a RF-07).
- P2 — A tabela de funcionalidades do roadmap está desatualizada (`project/ROADMAP.md`).

## DoD do conjunto

- [ ] `criar-projeto` CA-01 a CA-13 passam (testes automáticos ou conferência no app).
- [ ] CI verde na `main`.
- [ ] Conferido no app: criar um projeto, um com nome repetido e um com caractere proibido; cancelar não cria nada.
- [x] Tabela de funcionalidades do roadmap atualizada.

## Fases

| # | Fase | Sub-issue | Branch | Status | Atualizado |
|---|---|---|---|---|---|
| 1 | Painel "Criar novo" | — (issue #17) | `feat/17-criar-projeto` | em desenvolvimento | 23/12/2026 |

### Fase 1 — Painel "Criar novo"

- **Objetivo:** criar um projeto pelo app, do painel ao arquivo.
- **Passos:**
  - [x] Núcleo: comando `criar_projeto` (nome exato sem caracteres proibidos, sufixo `-2`, `_projeto.md` com `id`, `tipo`, `criado` e `propriedades`, subpastas)
  - [x] Leitura: campo `propriedades` da primária chega à interface
  - [x] Painel "Criar novo": nome, propriedades marcadas, Criar/Cancelar; pergunta antes de criar `projetos/` se faltar
  - [x] Testes do núcleo para CA-03 a CA-06, CA-09, CA-10, CA-12 e CA-13
  - [x] Atualizar a tabela de funcionalidades do roadmap
  - [ ] CI verde e conferência no app
- **Pronto quando:** `criar-projeto` CA-01 a CA-13 passam.

## Propostas em aberto

Nenhuma.
