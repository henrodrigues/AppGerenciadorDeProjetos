# Completar a Etapa 1

| Campo | Valor |
|---|---|
| Slug | `completar-a-etapa-1` |
| Issue pai | #1 |
| Status | resolvida |
| Criado em | 13/12/2026 |
| Última atualização | 19/12/2026 |
| Pesquisa / spec | `.specs/features/abrir-workspace/spec.md`, `.specs/features/leitura-de-paginas/spec.md` |

## Objetivo

Deixar abertura de workspace e leitura de páginas completas conforme as specs, com todo o trabalho já feito versionado e validado pelo CI.

## Problemas que esta atividade resolve

- P1 — Trabalho da Etapa 1 só na pasta de trabalho, sem commit, e Rust nunca compilado (`.specs/codebase/CONCERNS.md` C-01, C-02, C-17).
- P2 — Duas páginas com o mesmo `id` não são tratadas (AD-023; `leitura-de-paginas` RN-05).
- P3 — Uma pasta sem permissão derruba a leitura inteira (C-07; `leitura-de-paginas` RF-05).
- P4 — Pasta sem estrutura de workspace não pode ser preparada pelo app (AD-012; `abrir-workspace` RF-04).
- P5 — Arquivos `.md` sem cabeçalho não podem ser convertidos em página (AD-022, AD-038; `leitura-de-paginas` RF-07).

## DoD do conjunto

- [x] Os critérios de aceite de `abrir-workspace` passam.
- [x] Os critérios de aceite de `leitura-de-paginas` passam, exceto CA-12 (listas de valores, fora desta atividade).
- [x] CI verde na `main` (Rust compila e `cargo test` passa).
- [x] Itens de C-15 resolvidos, exceto listas de valores.

## Fases

| # | Fase | Sub-issue | Branch | Status | Atualizado |
|---|---|---|---|---|---|
| 1 | Consolidar a base atual | #2 | `feat/2-consolidar-base-atual` (PR #6, mesclado em `3b70bd8`) | concluída | 13/12/2026 |
| 2 | Leitura sem travar | #3 | `feat/3-leitura-sem-travar` (PR #7, merge squash) | concluída | 14/12/2026 |
| 3 | Preparar pasta nova | #4 | `feat/4-preparar-pasta-nova` (PR #8, merge squash) | concluída | 19/12/2026 |
| 4 | Converter arquivos soltos | #5 | `feat/5-converter-arquivos-soltos` (PR #9, commit de merge) | concluída | 19/12/2026 |

### Fase 1 — Consolidar a base atual

- **Objetivo:** versionar o trabalho que está só na pasta de trabalho e ter o primeiro CI verde.
- **Passos:**
  - [x] Enviar a `main` para o remoto, com o commit original único (o "first commit" local foi desfeito antes)
  - [x] Instalar e autenticar o `gh`
  - [x] Criar a issue pai (#1) e as 4 sub-issues (#2 a #5)
  - [x] Criar a branch `feat/2-consolidar-base-atual` a partir da sub-issue #2
  - [x] Fazer o commit na branch `feat/2-consolidar-base-atual` (`da7be16`): diálogo de pasta, leitura do frontmatter, tela inicial, título pelo nome do arquivo, identidade do app, README, `docs/` como histórico, `.specs/` e `CLAUDE.md`
  - [x] Abrir o PR com `Closes #2` (PR #6); CI verde na primeira tentativa, 6 de 6 testes
  - [x] Conferir no app (instalador do CI + `Downloads/teia-exemplo`): tela inicial, abrir pasta, contagem de páginas, trocar de workspace — tudo certo (13/12/2026)
- **Pronto quando:** PR mesclado com CI verde.

### Fase 2 — Leitura sem travar

- **Objetivo:** nenhum arquivo ou pasta problemática impede a leitura das demais páginas.
- **Passos:**
  - [x] IDs duplicados: a página mais recente (data de criação do arquivo) recebe `id` novo gravado no arquivo, com aviso `corrigido` (AD-023)
  - [x] Pasta sem permissão vira aviso `problema` em vez de erro geral (C-07)
  - [x] Testes: `troca_so_o_id`, `id_repetido_recebe_id_novo_na_copia_mais_recente`, `primaria_copiada_vira_projeto_novo`, `pasta_sem_permissao_vira_aviso`
  - [x] Interface separa "com problema" de "corrigido" no topo
  - [x] CI verde no PR #7 na primeira tentativa, 10 de 10 testes
  - [x] Conferir no app (instalador do CI + `Downloads/teia-exemplo`): cópia de tarefa com `id` repetido virou "1 corrigido" e só a linha `id:` da cópia mudou (14/12/2026)
- **Pronto quando:** `leitura-de-paginas` CA-06 e CA-14 passam.

### Fase 3 — Preparar pasta nova

- **Objetivo:** começar um workspace do zero pelo app.
- **Passos:**
  - [x] Ao abrir pasta sem estrutura, perguntar e, se confirmado, criar `projetos/`, `arquivos/` e `.app/` (AD-012)
  - [x] Recusar não cria nada e mantém o estado anterior
  - [x] Pasta que não existe mais mostra "Pasta não encontrada" com o caminho da própria pasta (CA-08)
  - [x] Testes: `verifica_a_situacao_da_pasta`, `prepara_pasta_vazia_e_abre_com_zero_paginas`, `preparar_nao_mexe_no_que_ja_existe`, `preparar_pasta_inexistente_da_erro`
  - [x] CI verde no PR #8 na primeira tentativa, 14 de 14 testes
  - [x] Conferir no app (instalador do PR #8): Criar preparou `teia-nova` e abriu com 0 páginas; Cancelar em `teia-teste-cancelar` voltou à tela inicial sem criar nada; pasta já preparada abre direto (19/12/2026)
- **Pronto quando:** `abrir-workspace` CA-06, CA-07 e CA-10 passam.

### Fase 4 — Converter arquivos soltos

- **Objetivo:** transformar `.md` sem cabeçalho em páginas sem trabalho manual.
- **Passos:**
  - [x] Listar os arquivos com problema, com o motivo (painel aberto ao clicar em "N com problema" ou "N corrigido")
  - [x] Oferecer conversão: deduzir tipo e ligação pela pasta e pedir confirmação (AD-022, AD-038)
  - [x] Conversão só acrescenta o cabeçalho; o texto fica intacto (RN-07)
  - [x] Testes: `deduz_conversao_pela_pasta`, `cabecalho_acrescentado_preserva_o_texto`, `arquivo_sem_cabecalho_vira_pagina_apos_conversao`, `converter_recusa_caminho_fora_de_projetos`
  - [x] Arquivo em pasta que não indica o tipo: escolher tarefa ou parte no painel de problemas (AD-041)
  - [x] CI verde no PR #9 na primeira tentativa, 18 de 18 testes
  - [x] Conferir no app (instalador do PR #9 + `teia-exemplo`): `Nota solta.md` virou tarefa pela pasta; `Ideias.md` (fora de `tarefas/` e `partes/`) virou página com o tipo escolhido no painel; só o cabeçalho foi acrescentado (19/12/2026)
- **Pronto quando:** `leitura-de-paginas` CA-08 e CA-13 passam.

## Validação

- Validada pelo responsável em 19/12/2026: P1 a P5 resolvidos (P3 coberto por teste automático). Ficam para outras atividades as listas de valores (AD-010, AD-039) e a pasta de projeto copiada inteira (Q-038).

## Propostas em aberto

- Pasta de projeto copiada inteira: religar as páginas da cópia à nova primária (Q-038, recomendação não aceita em 23/12/2026: fica como está por enquanto → AD-042).
