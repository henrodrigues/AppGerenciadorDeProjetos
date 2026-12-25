# Editor de página

| Campo | Valor |
|---|---|
| Slug | `editor-de-pagina` |
| Issue pai | #19 |
| Status | em desenvolvimento |
| Criado em | 23/12/2026 |
| Última atualização | 25/12/2026 |
| Pesquisa / spec | `.specs/features/editor-de-pagina/spec.md`; `mudancas-externas` RF-03 |

## Objetivo

Abrir qualquer página no app, editar as propriedades e o conteúdo em blocos, com tudo gravado no próprio arquivo sem estragar o que outras ferramentas escreveram.

## Problemas que esta atividade resolve

- P1 — Não há como ver nem editar uma página dentro do app (`editor-de-pagina` RF-01 a RF-07).
- P2 — `status` e `prioridade` ainda não usam listas de valores (AD-010, AD-039; `leitura-de-paginas` RN-04).
- P3 — Página aberta no editor e alterada fora do app (`mudancas-externas` RF-03, CA-05, CA-06).

## DoD do conjunto

- [ ] `editor-de-pagina` CA-01 a CA-13 passam (testes automáticos ou conferência no app).
- [ ] `mudancas-externas` CA-05 e CA-06 passam.
- [ ] `leitura-de-paginas` CA-12 passa (valor fora da lista entra na lista).
- [ ] CI verde na `main`.
- [ ] Conferido no app: abrir, editar propriedades e conteúdo, renomear, inserir imagem e abrir o arquivo num editor de texto comum.

## Fases

| # | Fase | Sub-issue | Branch | Status | Atualizado |
|---|---|---|---|---|---|
| 1 | Propriedades | #20 | `feat/20-propriedades-da-pagina` | concluída (PR #23) | 25/12/2026 |
| 2 | Conteúdo em blocos | #21 | `feat/21-conteudo-em-blocos` | concluída (PR #24) | 25/12/2026 |
| 3 | Imagens | #22 | `feat/22-imagens` | concluída (PR #25) | 25/12/2026 |

### Fase 1 — Propriedades

- **Objetivo:** abrir uma página e editar as propriedades e o título.
- **Passos:**
  - [x] Lista provisória de projetos e páginas na tela Página (até existir a base de dados)
  - [x] Painel de propriedades: `status`, `prioridade`, `prazo`, `tags` editáveis; `id`, `tipo` e projeto só leitura
  - [x] Gravar uma propriedade mudando só a linha dela no cabeçalho (AD-013)
  - [x] Trocar o título renomeia o arquivo (AD-025, AD-033); o título da primária é o nome da pasta e fica só leitura no M1
  - [x] Listas de valores em `.app/listas.yaml`, com valores novos incluídos (AD-010, AD-039, AD-045)
  - [x] Testes e CI verde; conferência no app (25/12/2026: status, valor novo na lista, prazo, tags, renomear e arquivo conferido)
- **Pronto quando:** `editor-de-pagina` CA-05, CA-06, CA-08, CA-09, CA-12 e `leitura-de-paginas` CA-12 passam.

### Fase 2 — Conteúdo em blocos

- **Objetivo:** editar o conteúdo da página em blocos, gravando sozinho.
- **Passos:**
  - [x] Milkdown com os blocos de AD-016 (sem imagens)
  - [x] Gravação automática após pausa ajustável (AD-026, RN-06)
  - [x] Trechos não reconhecidos preservados (AD-013): links e callouts do Obsidian, HTML e comentários voltam ao arquivo como estavam; testes de ida e volta no CI (`npm test`)
  - [x] Página alterada fora do app: recarrega ou pergunta (AD-015)
  - [x] Testes e CI verde; conferência no app (25/12/2026: escrever, blocos, arquivo conferido e mudança por fora recarregada; a pergunta de conflito, CA-06, ficou só no teste automático por ser difícil de cronometrar à mão)
- **Pronto quando:** `editor-de-pagina` CA-01 a CA-04, CA-07, CA-10, CA-11, CA-13 e `mudancas-externas` CA-05, CA-06 passam.

### Fase 3 — Imagens

- **Objetivo:** inserir imagens do computador na página.
- **Passos:**
  - [x] Copiar a imagem para `arquivos/<projeto>/` e apontar para ela no Markdown por caminho relativo (AD-034); nome repetido ganha `-2`, nada é sobrescrito
  - [x] Mostrar as imagens no editor (bloco de imagem do Crepe; caminhos do workspace lidos pelo Rust, links da internet direto)
  - [x] Testes: cópia e leitura no Rust; imagem de ida e volta no Markdown (`npm test`)
  - [x] Testes e CI verde; conferência no app (25/12/2026: inserir imagem, cópia em `arquivos/<projeto>/`, caminho no arquivo, nome repetido com `-2` e reabrir a página)
- **Pronto quando:** `editor-de-pagina` CA-03 passa.

## Propostas em aberto

- Colar uma imagem (print) direto no editor com Ctrl+V; hoje a imagem entra pelo bloco "Imagem" do menu `/`.
