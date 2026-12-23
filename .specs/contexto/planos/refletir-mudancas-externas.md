# Refletir mudanças externas

| Campo | Valor |
|---|---|
| Slug | `refletir-mudancas-externas` |
| Issue pai | #11 |
| Status | resolvida |
| Criado em | 20/12/2026 |
| Última atualização | 23/12/2026 |
| Pesquisa / spec | `.specs/features/mudancas-externas/spec.md` |

## Objetivo

Com um workspace aberto, o app percebe sozinho quando um arquivo de página é criado, alterado, renomeado ou apagado fora dele, e continua rápido com até 5.000 páginas (AD-021).

## Problemas que esta atividade resolve

- P1 — Mudanças feitas fora do app só aparecem ao reabrir o workspace (`mudancas-externas` RF-01, RF-02).
- P2 — O tempo de abertura de um workspace grande nunca foi medido (`mudancas-externas` RF-04; `codebase/CONCERNS.md` C-14).

## DoD do conjunto

- [x] `mudancas-externas` CA-01 a CA-04 e CA-07 a CA-11 passam.
- [x] CI verde na `main`.
- [x] Conferido no app: editar, criar, renomear e apagar arquivos fora do app com o workspace aberto (criar e apagar no app; editar e renomear pelos testes automáticos CA-02 e CA-04).

## Fases

| # | Fase | Sub-issue | Branch | Status | Atualizado |
|---|---|---|---|---|---|
| 1 | Abrir rápido com 5.000 páginas | #12 | `feat/12-abrir-rapido-5000-paginas` | concluída (PR #14) | 22/12/2026 |
| 2 | Vigia de arquivos | #13 | `feat/13-vigia-de-arquivos` | concluída (PR #15) | 23/12/2026 |

### Fase 1 — Abrir rápido com 5.000 páginas

- **Objetivo:** saber quanto tempo a abertura leva com 5.000 páginas e garantir até 3 s.
- **Passos:**
  - [x] Teste de desempenho que gera 5.000 páginas e mede a leitura; roda no CI em passo próprio, com o tempo no log
  - [x] Medição no CI (PR #14): 5.000 páginas lidas em 661 ms, em build de depuração; não precisa otimizar, e a fase 2 pode reler tudo a cada mudança
  - [x] CA-09 e CA-10: o app só guarda o caminho do último workspace; teste `reabrir_rele_os_arquivos`
  - [x] CI verde e conferência no app com um workspace de 5.000 páginas (22/12/2026: abriu rápido)
- **Pronto quando:** `mudancas-externas` CA-07, CA-09 e CA-10 passam.

### Fase 2 — Vigia de arquivos

- **Objetivo:** refletir na tela, em até 2 s, o que mudou nos arquivos fora do app.
- **Passos:**
  - [x] Observar `projetos/` com a biblioteca `notify` e avisar a interface (espera 300 ms sem mudanças antes de avisar)
  - [x] Reler e atualizar a tela: relê tudo, como permitiu a medição da fase 1
  - [x] Testes: página nova, alterada, apagada, renomeada e cabeçalho apagado; mudança refletida em até 2 s com 5.000 páginas (CI do PR #15: 1.015 ms, em build de depuração)
  - [x] CI verde e conferência no app (23/12/2026: página nova, apagada, arquivo com problema e foto ignorada)
- **Pronto quando:** `mudancas-externas` CA-01 a CA-04, CA-08 e CA-11 passam.

## Validação

- Validada pelo responsável em 23/12/2026: P1 e P2 resolvidos. Abrir 5.000 páginas leva 528 ms e refletir uma mudança leva 1.015 ms (CI do PR #15, build de depuração). Editar e renomear ficam aceitos pelos testes automáticos até as telas mostrarem os campos das páginas. RF-03 (CA-05, CA-06) fica para a atividade do editor.

## Propostas em aberto

Nenhuma.
