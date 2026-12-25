# Fluxo de trabalho do Teia — GitHub + memória da IA

Guia de referência do fluxo, do problema identificado até a issue fechada, e de como a IA guarda o contexto para você não precisar repetir informações.

Projeto pessoal, com um único responsável: o fluxo é deliberadamente leve. As regras que a IA segue estão em `.specs/contexto/REGRAS.md`.

---

## 1. Visão geral

```
PESQUISA            Problemas identificados e especificados (.specs/)
   │
   ▼
AGRUPAMENTO         Problemas que se resolvem juntos → 1 ATIVIDADE = 1 issue pai
   │
   ▼
PLANO               A atividade ganha nome, plano e fases (.specs/contexto/planos/)
   │
   ▼
EXECUÇÃO            Cada fase entregável sozinha = 1 sub-issue → 1 branch → 1 PR
   │
   ▼
VALIDAÇÃO           Todas as sub-issues fechadas → confere o problema original → fecha a issue pai
```

Ao longo do caminho, a IA mantém três registros atualizados: o **diário**, os **planos** e as **decisões** (seção 7).

### Vocabulário

| Termo | O que é | No GitHub |
|---|---|---|
| **Atividade** | Conjunto de problemas que se resolvem juntos. Tem um **nome único** | Issue pai |
| **Plano** | Como a atividade será resolvida, dividido em fases | Corpo da issue pai (link) |
| **Fase** | Etapa do plano | Sub-issue, se puder ser mesclada sozinha |
| **Foco** | Atividade + fase em que estamos trabalhando agora | A sub-issue aberta |

> **Cuidado com as palavras:** neste repositório, *projeto*, *parte*, *tarefa*, *Kanban* e *base de dados* são conceitos do próprio app Teia. Para falar do fluxo, use sempre **atividade**, **fase** e **foco**.

---

## 2. Passo 1 — Pesquisa

**Objetivo:** entender o problema antes de pensar em solução.

1. Identifique um ou mais problemas (chamado, conversa, bug, pedido de setor).
2. Especifique cada problema: o que acontece, quem é afetado, como reproduzir ou evidenciar, qual o impacto.
3. Registre a especificação num lugar fixo:
   - funcionalidade nova ou mudança grande → `.specs/features/[slug]/spec.md`;
   - problema pontual → direto na descrição da issue.

**Pronto quando:** cada problema está descrito de forma que outra pessoa entenda sem perguntar nada.

---

## 3. Passo 2 — Agrupamento → Atividade (issue pai)

**Agrupe problemas quando eles:**
- ficam na mesma área ou funcionalidade do sistema;
- dependem da mesma mudança (mesma tabela, mesmo serviço, mesma tela);
- fazem sentido ir para produção na mesma entrega.

**Não agrupe** problemas que só são parecidos, mas não compartilham nenhum desses pontos.

Um problema que não se agrupa com nenhum outro vira uma **issue simples**, sem pai e sem sub-issues.

**Issue pai — conteúdo mínimo:**
- Título: o nome da atividade.
- Problemas que ela resolve, com link para a pesquisa ou spec.
- **DoD do conjunto:** como saber que o problema original foi resolvido.
- Link para o plano (`.specs/contexto/planos/[slug].md`).

---

## 4. Passo 3 — Plano e fases → Sub-issues

1. Com a IA, escreva o plano e **defina o nome da atividade** (curto e único; ele vira a chave em todos os registros).
2. Divida o plano em fases.
3. **Regra para virar sub-issue:** a fase pode ser revisada, testada e mesclada sozinha, sem quebrar nada.
   - Se puder → vira sub-issue.
   - Se não puder → junte com a fase de que depende; as duas viram uma única sub-issue.
4. Fase pequena demais (poucos arquivos, uma frase de escopo) pode ser só um passo dentro de outra fase.

---

## 5. Passo 4 — Execução

| Item | Padrão |
|---|---|
| Branch | Criada **na sub-issue** (Development → Create a branch), nunca na issue pai |
| Nome da branch | `tipo/NNN-slug`, por exemplo `feat/4-ids-duplicados` (NNN = número da sub-issue) |
| Commits | Padrão a definir em **Q-028** (`.specs/PERGUNTAS.md`). Enquanto não houver resposta: frase descritiva em português, no imperativo, sem ponto final, até 72 caracteres |
| PR | Uma por sub-issue, com `Closes #NNN` na descrição (fecha a sub-issue no merge) |
| Fases acopladas | Se duas fases só funcionam juntas, ficam na mesma branch e no mesmo PR |
| CI | O PR roda `.github/workflows/ci.yml`. Mescle só com o CI verde |
| Revisão | Trabalhando sozinho, o PR é uma autorrevisão: leia o diff antes do merge, sem esperar aprovação |
| Autonomia da IA | A IA cria branches, faz commit, push, abre PR e faz merge sem pedir permissão; merge só com CI verde e, se a fase muda o que se vê no app, depois do teste manual do usuário. Para começar uma fase ou atividade nova, pede permissão antes (`contexto/REGRAS.md`, Módulo: GitHub) |

---

## 6. Passo 5 — Validação e fechamento

1. Todas as sub-issues fechadas **não significa** que o problema foi resolvido.
2. Antes de fechar a issue pai, confira o **DoD do conjunto** contra o problema original da pesquisa.
3. Feche a issue pai **manualmente**, com um comentário curto do que foi validado.
   - O GitHub não fecha a pai sozinho. Se um dia quiser automatizar, existe o workflow *Sub-Issue Closer* do GitHub Next, mas aí a validação manual deixa de existir.
4. Peça à IA para marcar a atividade como `resolvida` no diário.

---

## 7. Memória da IA

Tudo fica em `.specs/contexto/`, versionado no repositório. As regras que a IA segue estão em `.specs/contexto/REGRAS.md`.

```
.specs/contexto/
├── REGRAS.md          # regras que a IA segue (edite aqui para mudar o fluxo)
├── DIARIO.md          # qual atividade está em foco, status e data de cada uma
├── DECISOES.md        # decisões vigentes de cada atividade
└── planos/
    ├── _MODELO.md     # modelo de plano
    └── [slug].md      # um plano por atividade
```

| Registro | Guarda | Como é atualizado |
|---|---|---|
| **Diário** | Atividade em foco, fase atual, status (`em desenvolvimento` ou `resolvida`), data da última atualização, próximo passo | Uma linha por atividade, editada no lugar. A mais recente fica no topo |
| **Planos** | O plano de resolução de cada atividade, com o status de cada fase | Um arquivo por atividade, atualizado a cada fase |
| **Decisões** | Nome da atividade + todas as decisões **vigentes** | Decisão nova sobre o mesmo tema **substitui** a antiga. O histórico fica no git |

**A chave é o nome da atividade.** O mesmo nome aparece no diário, no plano, nas decisões, na issue pai e no cabeçalho das respostas da IA.

### Cabeçalho das respostas

Toda resposta sobre uma atividade começa assim:

```
### Completar a Etapa 1 · Fase 2 — IDs duplicados
`em desenvolvimento` · atualizado em 13/12/2026 · issue #4
```

E, quando a IA mexer nos registros, termina com:

```
Contexto atualizado: diário · plano · decisões
```

### Relação com a `.specs/` (tlc-spec-driven)

| Arquivo | Escopo |
|---|---|
| `.specs/project/STATE.md` | Decisões sobre **como o app funciona** (regras, arquitetura, stack), com histórico (AD-NNN) |
| `.specs/PERGUNTAS.md` | Dúvidas sobre como o app deve funcionar (Q-NNN) |
| `.specs/contexto/DECISOES.md` | Decisões de cada **atividade**, somente as vigentes |
| `.specs/features/[slug]/spec.md` | O **quê** e o **porquê** (resultado da pesquisa) |
| `.specs/contexto/planos/[slug].md` | O **como** e em que ordem (plano e fases) |

Decisão sobre **o que o app faz** vai para o STATE.md. Decisão sobre **como executar a atividade** (ordem, abordagem, o que fica para depois) vai para DECISOES.md.

No Teia, as etapas de `docs/ROADMAP.md` e as funcionalidades de `.specs/project/ROADMAP.md` são boas candidatas a atividades.

---

## 8. Um dia de trabalho, na prática

| Você diz | A IA faz |
|---|---|
| `nova atividade: <descrição>` | Propõe um nome e um plano com fases. Depois da sua confirmação, cria o plano, abre a linha no diário e a seção em decisões |
| `onde paramos?` (ou `retomar`) | Lê o diário e mostra a atividade em foco, a fase e o próximo passo |
| `vamos para a fase N` | Muda o foco no diário e passa a usar o cabeçalho da nova fase |
| `decidido: <decisão>` | Grava (ou substitui) a decisão em DECISOES.md |
| `concluir fase` | Marca a fase como concluída no plano e atualiza diário e data |
| `concluir atividade` | Marca `resolvida` no diário e no plano (depois da validação da seção 6) |
| `status` | Lista as atividades `em desenvolvimento` com a data de cada uma |

Você não precisa usar essas frases exatas: a IA reconhece a intenção. Elas só deixam o fluxo previsível.

---

## 9. Como mudar o fluxo

O fluxo é modular. Cada elemento é uma seção `## Módulo:` em `REGRAS.md`.

- **Adicionar** um elemento (por exemplo, um registro de bloqueios ou uma estimativa de horas): crie uma nova seção `## Módulo: <nome>` em REGRAS.md dizendo o que guardar, onde e quando atualizar. Se for um registro novo, crie o arquivo em `.specs/contexto/`.
- **Remover** um elemento: apague a seção do módulo. Se ele tiver arquivo, apague o arquivo também.
- **Mudar o cabeçalho ou o rodapé:** edite o módulo correspondente.
- Atualize este guia para continuar refletindo as regras.

Ou simplesmente peça à IA: *"adicione ao fluxo um módulo de X"*. Ela edita a REGRAS.md e este guia.
