# Criar projeto

| Campo | Valor |
|---|---|
| Slug | `criar-projeto` |
| Issue pai | #17 |
| Status | resolvida |
| Criado em | 23/12/2026 |
| Última atualização | 23/12/2026 |
| Pesquisa / spec | `.specs/features/criar-projeto/spec.md` |

## Objetivo

Criar um projeto inteiro pelo app: o botão "Criar novo" abre um painel que pede o nome e as colunas da base, e o app cria a pasta do projeto, a página primária e as subpastas.

## Problemas que esta atividade resolve

- P1 — Hoje um projeto só nasce criando pastas e arquivos fora do app (`criar-projeto` RF-01 a RF-07).
- P2 — A tabela de funcionalidades do roadmap está desatualizada (`project/ROADMAP.md`).

## DoD do conjunto

- [x] `criar-projeto` CA-01 a CA-13 passam (testes automáticos ou conferência no app).
- [x] CI verde na `main` (CI do PR #18, que entra na `main` por commit de merge).
- [x] Conferido no app: criar um projeto, um com nome repetido e um com caractere proibido; cancelar não cria nada.
- [x] Tabela de funcionalidades do roadmap atualizada.

## Fases

| # | Fase | Sub-issue | Branch | Status | Atualizado |
|---|---|---|---|---|---|
| 1 | Painel "Criar novo" | — (issue #17) | `feat/17-criar-projeto` | concluída (PR #18) | 23/12/2026 |

### Fase 1 — Painel "Criar novo"

- **Objetivo:** criar um projeto pelo app, do painel ao arquivo.
- **Passos:**
  - [x] Núcleo: comando `criar_projeto` (nome exato sem caracteres proibidos, sufixo `-2`, `_projeto.md` com `id`, `tipo`, `criado` e `propriedades`, subpastas)
  - [x] Leitura: campo `propriedades` da primária chega à interface
  - [x] Painel "Criar novo": nome, propriedades marcadas, Criar/Cancelar; pergunta antes de criar `projetos/` se faltar
  - [x] Testes do núcleo para CA-03 a CA-06, CA-09, CA-10, CA-12 e CA-13
  - [x] Atualizar a tabela de funcionalidades do roadmap
  - [x] CI verde e conferência no app (23/12/2026: criar, nome repetido, caractere proibido, nome vazio e cancelar)
- **Pronto quando:** `criar-projeto` CA-01 a CA-13 passam.

## Validação

- Validada pelo responsável em 23/12/2026: P1 e P2 resolvidos. A pergunta antes de recriar `projetos/` (CA-08) ficou coberta só pelo teste automático do núcleo, porque só aparece se a pasta for apagada com o app aberto.

## Propostas em aberto

Nenhuma.
