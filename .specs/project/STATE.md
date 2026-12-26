# Estado do projeto

## Decisões
<!-- AD-NNN | data | decisão | motivo | origem (pergunta Q-NNN ou documento) -->

AD-001 a AD-008 vêm dos documentos do autor original e do código. A partir de AD-009, vêm das respostas do responsável. **Todas podem mudar durante os testes (AD-032).**

| ID | Data | Decisão | Motivo | Origem |
|---|---|---|---|---|
| AD-001 | 2026-12-01 | Desktop com Tauri 2 (Rust) + React + TypeScript + Vite | Stack em uso | `src-tauri/Cargo.toml:21`, `package.json:13-25`, commit `8381581` |
| AD-002 | 2026-12-01 | Os arquivos no disco são a fonte da verdade | Continuar editável fora do app | `docs/ESPECIFICACAO.md:11` |
| AD-003 | 2026-12-01 | Páginas em Markdown com frontmatter, como no Obsidian | Compatibilidade com outras ferramentas | `docs/ESPECIFICACAO.md:46` |
| AD-004 | 2026-12-01 | Toda página tem `id` fixo (ULID) que não muda ao renomear | Manter ligações estáveis | `docs/ESPECIFICACAO.md:50`, `docs/ROADMAP.md:14` |
| AD-005 | 2026-12-01 | Modelo primária → partes → tarefas, profundidade ilimitada, cada nó ligado só à origem | Organização em partes interligadas | `docs/ESPECIFICACAO.md:17-31` |
| AD-006 | 2026-12-01 | Estrutura do workspace: `.app/`, `projetos/`, `arquivos/` | Organização automática dos arquivos | `docs/ESPECIFICACAO.md:68-79` |
| AD-007 | 2026-12-01 | Dados internos do app são descartáveis e reconstruídos a partir dos arquivos | Arquivos são a fonte da verdade | `docs/ESPECIFICACAO.md:91`, `docs/ROADMAP.md:10` |
| AD-008 | 2026-12-01 | Uso pessoal, um computador; equipe fica para depois | Escopo inicial | `docs/ESPECIFICACAO.md:7-9` |
| AD-009 | 2026-12-12 | M1 = etapas 1 a 3 (abrir workspace, páginas, base de dados) | Menor conjunto que já organiza um projeto | Q-001 |
| AD-010 | 2026-12-12 | `status` e `prioridade` usam listas de valores editáveis por workspace | Filtros e cores consistentes sem engessar | Q-002 (mantida por AD-036) |
| AD-011 | 2026-12-12 | Todas as propriedades são editáveis direto nas células da base de dados | Comportamento da referência (Notion) | Q-003 |
| AD-012 | 2026-12-12 | Pasta sem estrutura: o app pergunta e, se confirmado, cria `projetos/`, `arquivos/` e `.app/` | Começar do zero sem alterar a pasta errada | Q-004 |
| AD-013 | 2026-12-12 | Ao gravar, propriedades e trechos não reconhecidos são preservados como estão; o editor os mostra como blocos não editáveis | Arquivos são a fonte da verdade | Q-005 |
| AD-014 | 2026-12-12 | Arquivos e pastas criados pelo app recebem nome simplificado, que acompanha o título; nome repetido ganha sufixo `-2` | Pasta legível fora do app; `id` garante as ligações | Q-006 (simplificação substituída por AD-033; a regra do sufixo continua) |
| AD-015 | 2026-12-12 | Página alterada fora do app enquanto aberta: recarrega se não houver edição pendente; senão, pergunta qual versão manter | Nenhuma versão se perde em silêncio | Q-007 |
| AD-016 | 2026-12-12 | Blocos do editor no M1: parágrafo, títulos, listas, lista de tarefas, citação, código, links, tabelas e imagens | Escolha do responsável | Q-008 (local das imagens: AD-034) |
| AD-017 | 2026-12-12 | A pasta `.specs/` é a fonte oficial da especificação; `docs/ESPECIFICACAO.md` vira histórico | Fica no repositório, versionada e acessível | Q-009 |
| AD-018 | 2026-12-12 | O Teia substitui principalmente o Notion e o Obsidian no uso pessoal | Problema declarado pelo responsável | Q-010 |
| AD-019 | 2026-12-12 | O responsável é o dono da conta `henrodrigues` no GitHub; autoria e identificador do app passam a usar esse usuário | Repositório transferido em 2026-12-12 | Q-011 |
| AD-020 | 2026-12-12 | Só Windows | Uso pessoal num computador | Q-012 |
| AD-021 | 2026-12-12 | Até 5.000 páginas: abrir em até 3 s; refletir mudança externa em até 2 s | Margem para uso pessoal | Q-013 |
| AD-022 | 2026-12-12 | Arquivos `.md` inválidos são listados com o motivo, e o app oferece convertê-los em página | Notas soltas viram páginas sem trabalho manual | Q-014 (regra da conversão: AD-038) |
| AD-023 | 2026-12-12 | IDs duplicados: a página mais recente recebe `id` novo e o usuário é avisado | Copiar arquivo é o caso mais comum | Q-015 |
| AD-024 | 2026-12-12 | A página primária não precisa de `projeto`; o projeto é ela própria | Evita informação repetida | Q-016 |
| AD-025 | 2026-12-12 | O título da página é o nome do arquivo | Como no Obsidian | Q-017 (detalhada em AD-033) |
| AD-026 | 2026-12-12 | O editor grava automaticamente após uma pausa curta na digitação | Combina com a sincronização automática | Q-018 |
| AD-027 | 2026-12-12 | Ao iniciar, o app mostra uma tela inicial com o último workspace para escolher, sem reabrir sozinho | Escolha do responsável | Q-019 |
| AD-028 | 2026-12-12 | A busca da base de dados procura no título e nas propriedades | Cobre o uso da grade | Q-020 |
| AD-029 | 2026-12-12 | Botão "Criar novo" cria uma nova base de dados por um painel de perguntas; nova tarefa nasce de um botão dentro do Kanban | Escolha do responsável | Q-021 (desdobramentos: AD-035 a AD-037) |
| AD-030 | 2026-12-12 | Página em mais de uma parte ou projeto: uma ligação principal (`pai`) e atalhos nas demais | Mantém uma ligação por nó na teia | Q-022 |
| AD-031 | 2026-12-12 | Mídia sincronizada por uma pasta do próprio cliente do drive; o Teia não integra nenhum serviço | Sem integração para manter | Q-027 |
| AD-032 | 2026-12-12 | As decisões podem mudar durante os testes; as regras-chave precisam ser fáceis de alterar, sem reescrever o app | Pedido do responsável | Resposta da rodada 1 |
| AD-033 | 2026-12-12 | O nome do arquivo é o título exato; só saem os caracteres proibidos no Windows (`\ / : * ? " < > |`). A pasta do projeto também usa o nome exato, e o título da página primária é o nome dessa pasta | Como no Obsidian; título e arquivo sempre iguais | Q-030 |
| AD-034 | 2026-12-12 | Imagens inseridas no editor ficam em `arquivos/<projeto>/` | Mídia fora do git, na estrutura já definida | Q-031 |
| AD-035 | 2026-12-12 | "Criar novo" cria um projeto inteiro: pasta, página primária e sua base | Uma base por projeto (AD-005) | Q-032 |
| AD-036 | 2026-12-12 | O painel de criação pergunta o nome e as colunas da base | Dá propósito ao painel sem mudar AD-010 | Q-033 |
| AD-037 | 2026-12-12 | Tarefas isoladas e partes nascem por um botão de nova linha na própria base; tarefas das partes nascem no Kanban | A primária não tem Kanban | Q-034 (tipo da linha: Q-037) |
| AD-038 | 2026-12-12 | Conversão de arquivo em página: o app deduz tipo e ligação pela pasta (`tarefas/` → tarefa isolada, `partes/` → parte, ligadas à primária) e pede confirmação | Rápido e sem surpresa | Q-035 |
| AD-039 | 2026-12-12 | Valor de `status` ou `prioridade` fora da lista, vindo de fora do app, é aceito e incluído na lista | Arquivos são a fonte da verdade | Q-036 |
| AD-040 | 2026-12-13 | Fluxo de trabalho: atividade = issue pai, fase = sub-issue com branch própria, issue pai fechada após validação manual; contexto da IA em `.specs/contexto/` (diário, planos, decisões por atividade) | Retomar o trabalho sem repetir contexto | Pedido do responsável; `.specs/FLUXO_DE_TRABALHO.md` |
| AD-041 | 2026-12-19 | Arquivo sem cabeçalho em pasta do projeto que não indica o tipo (fora de `tarefas/` e `partes/`): a lista de problemas oferece a conversão e o usuário escolhe tarefa ou parte, ligada à primária; fora da pasta de um projeto não há conversão | Converter sem mover o arquivo; todo arquivo solto fica listado no painel de problemas | Q-039 |
| AD-042 | 2026-12-23 | Pasta de projeto copiada inteira: por enquanto nada especial; vale só AD-023 (as páginas da cópia ganham `id` novo, com aviso) e as ligações continuam no projeto original; o usuário apaga a cópia à mão. O app não tem como impedir a cópia feita fora dele | O responsável não precisa duplicar projetos agora; o assunto pode voltar se fizer falta | Q-038 |
| AD-043 | 2026-12-23 | As propriedades que viram colunas da base ficam no cabeçalho da página primária, no campo `propriedades` (ex.: `propriedades: [status, prioridade, prazo, tags]`). O painel "Criar novo" oferece `status`, `prioridade`, `prazo`, `tags` e `criado`; as quatro primeiras vêm marcadas | Arquivos são a fonte da verdade (AD-002); editável fora do app | Escolha do responsável (detalha AD-036) |
| AD-044 | 2026-12-23 | O editor de conteúdo usa o Milkdown (ProseMirror com Markdown como formato de origem) | É o que mais respeita o Markdown do arquivo, inclusive o escrito fora do app (AD-002, AD-013) | Escolha do responsável |
| AD-045 | 2026-12-23 | As listas de valores de `status` e `prioridade` ficam em `.app/listas.yaml`, editável à mão. Padrão: status [A fazer, Em andamento, Feito]; prioridade [Alta, Média, Baixa]. Se o arquivo sumir, o app o recria com o padrão mais os valores já usados nas páginas (AD-039) | Ordem e valores escolhidos pelo usuário; nada se perde se `.app/` for apagada (AD-007) | Escolha do responsável (detalha AD-010) |
| AD-046 | 2026-12-25 | No M1, o botão de nova linha pergunta se é tarefa ou parte; a coluna `tipo` fica travada até o M2 | Atende AD-037 sem antecipar a transformação de tarefa em parte | Q-037 |
| AD-047 | 2026-12-25 | A grade da base de dados fica na aba Base de dados, com um seletor de projeto; clicar no título de uma linha abre a página na aba Página | Usa a tela que já existe na navegação | Escolha do responsável |
| AD-048 | 2026-12-25 | As colunas do Kanban de uma parte começam com os valores da lista de status, na ordem da lista; a coluna de um cartão é o `status` da tarefa, e arrastar o cartão muda o `status`. Substitui a propriedade `coluna` de `docs/ESPECIFICACAO.md:55` | Kanban e base mostram o mesmo dado, como a visão "Por status" do Notion | Q-025 (colunas personalizadas: AD-051) |
| AD-049 | 2026-12-25 | No M2, tarefa isolada vira parte pela célula Tipo ou pelo painel da página, com confirmação; o arquivo sai de `tarefas/` e vai para `partes/`, com o mesmo `id`. Parte não volta a ser tarefa | A pasta continua indicando o tipo (AD-038); destrava o que AD-046 travou no M1 | Q-040 |
| AD-050 | 2026-12-25 | A aba Kanban tem um seletor de projeto (o mesmo da Base de dados) e um seletor de parte; linhas de parte na grade e o painel da página de uma parte têm o atalho "Abrir Kanban" | Mesmo padrão da base (AD-047), com caminho direto de onde a parte aparece | Escolha do responsável |
| AD-051 | 2026-12-26 | Cada parte escolhe e ordena os valores de status que viram colunas do seu Kanban, no campo `colunas: [...]` do próprio arquivo; sem o campo, valem todos os valores da lista. Coluna nova inclui o valor na lista de status. Cartão com status fora das colunas da parte continua aparecendo, numa coluna no fim | Personaliza por parte sem separar Kanban e status (AD-048); usa o campo previsto em `docs/ESPECIFICACAO.md:63` | Q-041 |
| AD-052 | 2026-12-26 | Excluir uma parte sobe o que está dentro um nível: as filhas diretas passam a ter como `pai` o `pai` da parte excluída (tarefas de uma secundária viram tarefas isoladas) | Nada se perde ao excluir | Q-024 |
| AD-053 | 2026-12-26 | Excluir uma página manda o arquivo para a Lixeira do sistema, de onde pode ser restaurado | Exclusão reversível pelo próprio Windows | Q-042 |
| AD-054 | 2026-12-26 | Tarefa de uma parte vira parte terciária pelo cartão do Kanban ou pelo painel da página, pelas regras de AD-049: o arquivo vai para `partes/` e o `pai` continua sendo a parte de cima | Mesma ação de AD-049 em qualquer nível (`docs/ESPECIFICACAO.md:28`) | Escolha do responsável (atividade "Partes aninhadas") |

## Bloqueios

Nenhuma pergunta bloqueante em aberto. Q-037 (importante) segue com a recomendação como suposição.

## Pendências

- Completar a Etapa 1 conforme as decisões (C-15): fases 2 a 4 da atividade "Completar a Etapa 1". Listas de valores ficam para a atividade do editor e da base de dados.

Feito em 2026-12-12 e versionado no PR #6 (13/12/2026), com CI verde: tela inicial (AD-027), título pelo nome do arquivo (AD-025, AD-033), autoria e identificador (AD-019), README e `docs/` como histórico (AD-017), linha solta do README removida.

## Ideias adiadas

- Equipe e pasta compartilhada (`docs/ESPECIFICACAO.md:9`).
- Objetivos no app (`docs/ESPECIFICACAO.md:10`) — Q-023.

## Handoff

- Última sessão: 2026-12-13 — fluxo de trabalho e memória de contexto adicionados (AD-040, `.specs/contexto/`).
- Próximo passo: atividade "Completar a Etapa 1" criada em 2026-12-13; acompanhar em `.specs/contexto/DIARIO.md`.
