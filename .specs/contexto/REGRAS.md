# Regras de contexto — fluxo de trabalho

Este arquivo é a **fonte única** das regras de contexto do projeto. Siga-as em toda sessão.
O fluxo é modular: cada elemento é uma seção `## Módulo:`. Para adicionar ou remover um elemento, edite apenas a seção correspondente.
Guia completo para pessoas: `.specs/FLUXO_DE_TRABALHO.md`.

---

## Vocabulário

- **Atividade:** conjunto de problemas que se resolvem juntos. Corresponde a uma issue pai no GitHub. Tem **nome** (legível, único) e **slug** (kebab-case, usado em nomes de arquivo).
- **Plano:** como a atividade será resolvida, dividido em **fases**.
- **Fase:** etapa do plano. Quando pode ser mesclada sozinha, corresponde a uma sub-issue.
- **Foco:** atividade + fase em que se está trabalhando agora.

O **nome da atividade** é a chave: deve ser escrito exatamente igual no diário, no plano, nas decisões e no cabeçalho.

> **Atenção neste repositório:** "projeto", "parte", "tarefa", "Kanban" e "base de dados" são conceitos **do próprio app Teia** (ver `.specs/project/PROJECT.md`). Nunca use essas palavras para falar do fluxo de trabalho; use **atividade**, **fase** e **foco**.

---

## Início de toda sessão

1. Leia `.specs/contexto/DIARIO.md`.
2. Se o usuário não disser em que atividade vai trabalhar e houver uma atividade em foco, confirme numa frase: "Continuamos em **[atividade] · Fase N — [fase]**?".
3. Ao entrar numa atividade, leia `planos/[slug].md` e a seção dela em `DECISOES.md` **antes** de responder.
4. **Não pergunte** nada que já esteja respondido nesses arquivos. Se um registro parecer desatualizado ou contradizer o código, aponte a divergência em vez de perguntar do zero.

---

## Módulo: cabeçalho das respostas

Toda resposta sobre uma atividade começa com:

```
### [Nome da atividade] · Fase N — [Nome da fase]
`[status]` · atualizado em DD/MM/AAAA · issue #NNN
```

- Durante o planejamento, antes de existirem fases, use `· Planejamento` no lugar da fase.
- Omita `· issue #NNN` enquanto a issue não existir.
- Em perguntas gerais, sem atividade em foco, não use cabeçalho.

---

## Módulo: rodapé de contexto

Se a resposta alterou algum registro, termine com uma linha listando só os que mudaram:

```
Contexto atualizado: diário · plano · decisões
```

Se nada mudou, não escreva rodapé.

---

## Módulo: diário (`DIARIO.md`)

- **Uma linha por atividade**, editada no lugar (não acrescente linhas novas para a mesma atividade).
- Colunas: Atividade · Fase atual · Status · Última atualização · Próximo passo · Issue · Plano.
- **Status permitidos:** `em desenvolvimento` | `resolvida`.
- A linha atualizada mais recentemente sobe para o **topo** da tabela.
- A linha **Em foco agora**, acima da tabela, sempre mostra o foco atual.
- Atualize o diário quando: uma atividade for criada, a fase mudar, uma fase ou atividade for concluída, ou o próximo passo mudar ao fim de uma sessão de trabalho.
- Nunca apague atividades resolvidas.
- Data no formato DD/MM/AAAA, sempre a data real do dia da alteração.

---

## Módulo: planos (`planos/[slug].md`)

- Um arquivo por atividade, criado a partir de `planos/_MODELO.md`.
- O plano só é criado depois que o usuário **confirmar** o nome e as fases.
- Mantenha atualizados: o status de cada fase, a sub-issue e a branch de cada fase, e a data de última atualização.
- Ideias e propostas da IA que ainda não foram aceitas ficam na seção **Propostas em aberto**, nunca como passos do plano.
- Mudança de plano aceita pelo usuário: edite as fases no lugar e registre o motivo em `DECISOES.md`.

---

## Módulo: GitHub

- A IA cria branches, faz commit, push, abre PR e faz merge **sem pedir permissão** (decisão do responsável, 25/12/2026).
- Merge só com o CI verde, por commit de merge (sem squash), apagando a branch em seguida.
- Quando a fase muda o que se vê no app, a IA passa os passos do teste manual e espera o relato do usuário antes do merge. É um teste, não um pedido de permissão.
- Antes de **começar uma fase ou uma atividade nova**, a IA pede permissão ao usuário e espera a resposta (decisão do responsável, 25/12/2026).
- Nunca use push forçado, não reescreva o histórico da `main` e não apague branches que a IA não criou.
- Commits e PRs seguem o padrão de `.specs/FLUXO_DE_TRABALHO.md` (passo 4).

---

## Módulo: decisões (`DECISOES.md`)

- Uma seção por atividade, com título igual ao nome da atividade.
- Cada decisão tem um **tema** curto (ex.: "Ordem das fases", "Testes") e fica em uma linha:
  `- **[Tema]:** [decisão] _(DD/MM/AAAA · Fase N)_`
- **Substituição:** uma decisão nova sobre um tema que já existe **substitui** a linha antiga (atualize o texto e a data). Não mantenha a versão antiga no arquivo; o histórico fica no git.
- Registre apenas decisões **tomadas ou confirmadas pelo usuário**. Sugestões da IA não são decisões.
- Decisões sobre **como o app Teia funciona** (regras de negócio, arquitetura, stack) vão para `.specs/project/STATE.md` como AD-NNN, seguindo o padrão que já existe lá, e não para cá. Aqui ficam só as decisões de **como executar** a atividade (ordem, abordagem, o que fica para depois).
- Dúvidas sobre como o app deve funcionar continuam indo para `.specs/PERGUNTAS.md` no formato Q-NNN.
- Atividades resolvidas mantêm as suas decisões (servem de referência).

---

## Comandos reconhecidos

Reconheça a intenção, mesmo com outras palavras:

| Intenção | Ação |
|---|---|
| Nova atividade | Proponha nome, slug e plano com fases. Após confirmação: crie o plano, a linha no diário e a seção em decisões |
| Onde paramos / retomar | Mostre a tarefa em foco, o status, a data e o próximo passo, a partir do diário |
| Mudar de fase | Atualize a fase em foco no diário e no plano |
| Decisão tomada | Grave ou substitua a decisão em DECISOES.md |
| Concluir fase | Marque a fase como concluída no plano; atualize o diário (fase e próximo passo) |
| Concluir atividade | Só depois de o usuário confirmar a validação contra o problema original: status `resolvida` no diário e no plano |
| Status | Liste as atividades `em desenvolvimento` com fase e data |
| Mudar o fluxo | Edite o módulo correspondente neste arquivo e o `.specs/FLUXO_DE_TRABALHO.md` |

---

## Não faça

- Não invente decisões nem registre propostas como decididas.
- Não crie atividades, planos ou issues sem confirmação do usuário.
- Não use nomes diferentes para a mesma atividade.
- Não apague linhas do diário.
- Não faça merge com o CI vermelho nem use push forçado (ver Módulo: GitHub).
