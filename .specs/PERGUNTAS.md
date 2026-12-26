# Perguntas para o responsável pelo projeto

Criado em 2026-12-12 pelo spec-writer. Ordenado por prioridade. Quando uma pergunta for respondida, ela é marcada como `✅ Respondida em [data] → AD-NNN` e continua aqui para manter o histórico.

| Prioridade | Em aberto | Respondidas |
|---|---|---|
| Bloqueante | — | Q-001 a Q-008, Q-030 a Q-034 |
| Importante | — | Q-009 a Q-021, Q-035 a Q-039 |
| Importante (M2) | — | Q-040, Q-041, Q-042 |
| Pode esperar | Q-023, Q-026, Q-028, Q-029 | Q-022, Q-024, Q-025, Q-027 |

Rodada 2 (2026-12-12): Q-030 a Q-036 surgiram das respostas da rodada 1. As decisões podem mudar durante os testes (AD-032).

---

# Bloqueantes

## Q-030 — Título pelo nome do arquivo × nome simplificado

**✅ Respondida em 2026-12-12 → AD-033:** Nome do arquivo = título exato; só saem os caracteres proibidos no Windows; o título da primária é o nome da pasta do projeto (recomendação aceita). Substitui a simplificação de AD-014.

- **Prioridade:** bloqueante
- **Rótulo:** Nome/título
- **Afeta:** features/leitura-de-paginas/spec.md › RF-04; features/criar-projeto/spec.md › RF-04, RF-05, CA-05; features/editor-de-pagina/spec.md › RF-07, CA-08; project/ROADMAP.md › nomenclatura-automatica
- **Contexto:** AD-025 (Q-017) definiu que o título é o nome do arquivo. AD-014 (Q-006) definiu que o app cria nomes simplificados ("Vídeo Institucional" → `video-institucional`). Juntas, as páginas criadas pelo app teriam o título `video-institucional`. Além disso, a página primária se chama sempre `_projeto.md` (`docs/ESPECIFICACAO.md:73`), então o título dela seria `_projeto`.
- **Pergunta:** Como conciliar o título vindo do nome do arquivo com os nomes que o app cria?
- **Opções:**
  1. **Nome do arquivo = título exato** — acentos e espaços mantidos, só saem os caracteres proibidos no Windows (`\ / : * ? " < > |`); o título da primária é o nome da pasta do projeto; revisa AD-014
  2. **Manter nome simplificado; título numa propriedade `titulo` do cabeçalho** — revisa AD-025
  3. **Manter as duas decisões** — títulos aparecem simplificados (`video-institucional`)
- **Recomendação:** Nome do arquivo = título exato — é como o Obsidian funciona, uma das duas referências (AD-018), e mantém título e arquivo sempre iguais.
- **Se não respondida:** criar projeto, renomear página e exibir títulos ficam travados.

## Q-031 — Onde ficam as imagens no M1

**✅ Respondida em 2026-12-12 → AD-034:** Em `arquivos/<projeto>/` (recomendação aceita).

- **Prioridade:** bloqueante
- **Rótulo:** Imagens
- **Afeta:** features/editor-de-pagina/spec.md › RF-03, CA-03
- **Contexto:** AD-016 (Q-008) colocou imagens no editor do M1. A pasta de mídia `arquivos/` só estava prevista para o M4 (`docs/ROADMAP.md:31-34`), e a mídia fica fora do git (`docs/ESPECIFICACAO.md:90`).
- **Pergunta:** Quando o usuário insere uma imagem numa página, onde o arquivo da imagem deve ser guardado?
- **Opções:**
  1. **Em `arquivos/<projeto>/`** — antecipa só essa parte do M4; mídia continua fora do git
  2. **Numa subpasta junto da página, em `projetos/`** — vai para o git; o repositório cresce
  3. **Só imagens por link externo no M1** — nada é copiado; imagens locais ficam para o M4
- **Recomendação:** Em `arquivos/<projeto>/` — segue a estrutura e a regra de mídia já definidas.
- **Se não respondida:** inserir imagem fica fora dos critérios de aceite do editor.

## Q-032 — "Criar novo" cria um projeto?

**✅ Respondida em 2026-12-12 → AD-035:** Sim; "Criar novo" cria o projeto inteiro (recomendação aceita).

- **Prioridade:** bloqueante
- **Rótulo:** Criar novo
- **Afeta:** features/criar-projeto/spec.md › Contexto (suposição)
- **Contexto:** AD-029 (Q-021): o botão "Criar novo" cria uma nova base de dados por um painel de perguntas. Pela especificação, cada projeto tem exatamente uma base de dados, na página primária (`docs/ESPECIFICACAO.md:26`).
- **Pergunta:** Criar uma nova base de dados é o mesmo que criar um novo projeto?
- **Opções:**
  1. **Sim** — "Criar novo" cria o projeto inteiro: pasta, página primária e sua base
  2. **Não; um projeto pode ter várias bases** — muda o modelo de projeto (AD-005)
- **Recomendação:** Sim — mantém o modelo atual, uma base por projeto.
- **Se não respondida:** a spec de criar projeto segue com a opção 1 como suposição.

## Q-033 — Perguntas do painel de criação

**✅ Respondida em 2026-12-12 → AD-036:** Nome e colunas da base; valores de status e prioridade continuam por workspace (recomendação aceita).

- **Prioridade:** bloqueante
- **Rótulo:** Painel
- **Afeta:** features/criar-projeto/spec.md › RF-02, CA-02; features/base-de-dados/spec.md › RF-02, CA-02
- **Contexto:** AD-029 (Q-021) define um painel de perguntas para criar a base. AD-010 (Q-002) define listas de valores editáveis por workspace. Se o painel perguntar pelos valores, as listas passam a ser por projeto.
- **Pergunta:** O que o painel de criação deve perguntar?
- **Opções:**
  1. **Só o nome**
  2. **Nome e colunas da base** — quais propriedades aparecem; valores de status e prioridade continuam por workspace
  3. **Nome, colunas e valores de status e prioridade** — listas passam a ser por projeto; revisa AD-010
  4. **Nome, colunas, valores e partes iniciais**
- **Recomendação:** Nome e colunas da base — dá propósito ao painel sem mudar AD-010.
- **Se não respondida:** o painel pede só o nome, e as colunas usam a lista padrão de base-de-dados RF-02.

## Q-034 — Como criar tarefas isoladas e partes no M1

**✅ Respondida em 2026-12-12 → AD-037:** Botão de nova linha na própria base (recomendação aceita). Tipo da nova linha → ver Q-037.

- **Prioridade:** bloqueante
- **Rótulo:** Tarefas M1
- **Afeta:** features/base-de-dados/spec.md › RF-07, CA-07; project/ROADMAP.md › Marcos
- **Contexto:** AD-029 (Q-021): nova tarefa nasce de um botão dentro do Kanban. Mas a página primária não tem Kanban (`docs/ESPECIFICACAO.md:26`), e as tarefas isoladas são linhas da base dela (`docs/ESPECIFICACAO.md:19`). O Kanban só chega no M2 (AD-009). Hoje, no M1, não haveria como criar nenhuma linha na base.
- **Pergunta:** Como o usuário cria tarefas isoladas e partes na base de dados da página primária?
- **Opções:**
  1. **Botão de nova linha na própria base** — tarefas isoladas e partes nascem ali; tarefas das partes nascem no Kanban (M2)
  2. **Trazer o Kanban para o M1** — M1 passa a ser etapas 1 a 4; revisa AD-009; tarefas isoladas continuam sem lugar
  3. **Sem criação no M1** — linhas só criadas fora do app até o M2
- **Recomendação:** Botão de nova linha na própria base — é o único lugar onde tarefas isoladas existem, e o Kanban continua sendo o lugar das tarefas das partes.
- **Se não respondida:** a base de dados do M1 só mostra páginas criadas fora do app.

## Q-001 — Conteúdo do primeiro marco

**✅ Respondida em 2026-12-12 → AD-009:** Etapas 1 a 3.

- **Prioridade:** bloqueante
- **Rótulo:** Escopo M1
- **Afeta:** project/ROADMAP.md › Marcos; project/PROJECT.md › Escopo; project/STATE.md › Bloqueios; todas as `features/*/spec.md`
- **Contexto:** `docs/ROADMAP.md` divide o trabalho em 7 etapas. Só ler páginas (Etapa 1) não permite gerir nada; a base de dados (Etapa 3) é a primeira tela que organiza um projeto. O Kanban (Etapa 4) é o que diferencia o Teia.
- **Pergunta:** Qual conjunto de etapas forma a primeira versão utilizável do Teia (M1)?
- **Opções:**
  1. **Etapas 1 a 3** — abrir workspace, páginas e base de dados; entrega mais cedo, sem Kanban
  2. **Etapas 1 a 4** — inclui partes e Kanban; mais completo, demora mais
  3. **Etapas 1 e 2** — só abrir, criar e editar páginas; menor, mas sem visão do projeto
- **Recomendação:** Etapas 1 a 3 — é o menor conjunto em que já dá para acompanhar um projeto, e segue a ordem do roadmap atual.
- **Se não respondida:** os documentos seguem com a opção 1 como proposta.

## Q-002 — Propriedades e valores permitidos

**✅ Respondida em 2026-12-12 → AD-010:** Lista editável por workspace (recomendação aceita). Pode ser revista por Q-033.

- **Prioridade:** bloqueante
- **Rótulo:** Propriedades
- **Afeta:** features/leitura-de-paginas/spec.md › RN-04, CA-10; features/editor-de-pagina/spec.md › RF-04, CA-05; features/base-de-dados/spec.md › RF-02, CA-02, Fora do escopo; codebase/CONCERNS.md › C-10
- **Contexto:** A especificação mostra um exemplo (`status: Em andamento`, `prioridade: Alta`, `prazo: 2026-12-15`) mas deixa em aberto a "lista final de propriedades" (`docs/ESPECIFICACAO.md:48-61`, `docs/ROADMAP.md:43`). Sem isso não dá para definir colunas da base de dados nem o que o painel aceita.
- **Pergunta:** Como devem funcionar `status` e `prioridade`?
- **Opções:**
  1. **Lista fixa** — você define os valores agora (ex.: prioridade Alta/Média/Baixa); simples e consistente
  2. **Lista editável por workspace** — o app sugere valores e você pode criar novos; mais flexível
  3. **Texto livre** — qualquer valor; mais simples, mas filtros e cores ficam desorganizados
- **Recomendação:** Lista editável por workspace — mantém filtros e cores consistentes sem engessar.
- **Se não respondida:** colunas da base e validação do painel ficam travadas. Datas (`prazo`, `criado`) serão tratadas no formato AAAA-MM-DD do exemplo.

## Q-003 — Edição direto na base de dados

**✅ Respondida em 2026-12-12 → AD-011:** Sim, em todas as propriedades (recomendação aceita).

- **Prioridade:** bloqueante
- **Rótulo:** Edição base
- **Afeta:** features/base-de-dados/spec.md › RF-09, CA-09
- **Contexto:** A base de dados segue a tabela do Notion (`docs/ESPECIFICACAO.md:38`), onde se edita na célula. O roadmap lista "ferramentas da base de dados para as tarefas isoladas" como em aberto (`docs/ROADMAP.md:45`).
- **Pergunta:** Na base de dados, dá para editar os valores direto nas células?
- **Opções:**
  1. **Sim, em todas as propriedades** — como no Notion; mais rápido para o dia a dia
  2. **Só algumas** (ex.: status, prioridade, prazo) — o resto pelo painel da página
  3. **Não** — a base só mostra; editar sempre pela página
- **Recomendação:** Sim, em todas as propriedades — é o comportamento da referência citada.
- **Se não respondida:** CA-09 da base de dados fica sem resultado esperado.

## Q-004 — Abrir pasta sem estrutura de workspace

**✅ Respondida em 2026-12-12 → AD-012:** Perguntar e criar (recomendação aceita).

- **Prioridade:** bloqueante
- **Rótulo:** Pasta nova
- **Afeta:** features/abrir-workspace/spec.md › RF-04, CA-05; features/criar-projeto/spec.md › RF-06, CA-05
- **Contexto:** Hoje, ao abrir uma pasta sem `projetos/`, o app só mostra "Pasta não encontrada" (`src-tauri/src/workspace.rs:76-79`). A especificação diz que o app "cria, nomeia e organiza os arquivos sozinho" (`docs/ESPECIFICACAO.md:7`), mas não fala de como começa um workspace novo.
- **Pergunta:** O que o app deve fazer quando a pasta escolhida não tem a estrutura de workspace?
- **Opções:**
  1. **Perguntar e criar** — oferece criar `projetos/`, `arquivos/` e `.app/` na pasta
  2. **Criar sem perguntar** — mais rápido, mas pode bagunçar uma pasta escolhida por engano
  3. **Recusar** — só abre pastas já preparadas (comportamento atual)
- **Recomendação:** Perguntar e criar — permite começar do zero sem risco de alterar a pasta errada.
- **Se não respondida:** vale o comportamento atual (recusar), e não há como começar um workspace pelo app.

## Q-005 — Preservar o que o app não reconhece

**✅ Respondida em 2026-12-12 → AD-013:** Preservar como estão (recomendação aceita).

- **Prioridade:** bloqueante
- **Rótulo:** Preservação
- **Afeta:** features/editor-de-pagina/spec.md › RN-02, CA-09; features/leitura-de-paginas/spec.md › RN-06
- **Contexto:** Os arquivos podem ser editados em outras ferramentas (`docs/ESPECIFICACAO.md:11`), que podem incluir propriedades extras ou formatação que o editor do Teia não entende. Editores em blocos costumam reescrever o arquivo inteiro ao salvar.
- **Pergunta:** Ao gravar uma página, o que acontece com propriedades e trechos que o Teia não reconhece?
- **Opções:**
  1. **Preservar como estão** — nada se perde; o editor mostra esses trechos como blocos não editáveis
  2. **Preservar propriedades, normalizar o texto** — o cabeçalho fica intacto, mas a formatação do texto pode mudar
  3. **Reescrever no padrão do Teia** — mais simples, pode apagar o que outras ferramentas escreveram
- **Recomendação:** Preservar como estão — é a consequência direta de os arquivos serem a fonte da verdade.
- **Se não respondida:** o editor fica travado, porque essa escolha define como ele grava.

## Q-006 — Nomes de arquivos e pastas criados pelo app

**✅ Respondida em 2026-12-12 → AD-014:** Nome simplificado, acompanha o título (recomendação aceita). Conflita com Q-017 → ver Q-030.

- **Prioridade:** bloqueante
- **Rótulo:** Nomes
- **Afeta:** features/criar-projeto/spec.md › RF-04, RN-03, CA-03, CA-08; features/editor-de-pagina/spec.md › RF-06, CA-07; project/ROADMAP.md › nomenclatura-automatica
- **Contexto:** A estrutura usa `nome-do-projeto` (`docs/ESPECIFICACAO.md:72`), sugerindo minúsculas com hífens, mas a "regra completa de nomenclatura" está em aberto (`docs/ROADMAP.md:42`). Como a identidade da página é o `id` (`docs/ESPECIFICACAO.md:50`), renomear arquivos não quebra ligações.
- **Pergunta:** Como o app deve nomear pastas e arquivos, e o que acontece quando o título muda?
- **Opções:**
  1. **Nome simplificado, fixo na criação** — "Vídeo Institucional" vira `video-institucional`; mudar o título não renomeia; repetido ganha sufixo `-2`
  2. **Nome simplificado, acompanha o título** — renomeia o arquivo quando o título muda; repetido ganha sufixo `-2`
  3. **Nome igual ao título** — com acentos e espaços; mais legível, menos portátil
- **Recomendação:** Nome simplificado, acompanha o título — mantém a pasta legível fora do app, e o `id` garante as ligações.
- **Se não respondida:** criar projeto e renomear páginas ficam travados.

## Q-007 — Página alterada fora do app enquanto está aberta

**✅ Respondida em 2026-12-12 → AD-015:** Recarregar se não houver edição pendente; senão, perguntar (recomendação aceita).

- **Prioridade:** bloqueante
- **Rótulo:** Conflito
- **Afeta:** features/mudancas-externas/spec.md › RF-03, CA-05
- **Contexto:** O app deve perceber mudanças externas (`docs/ESPECIFICACAO.md:82`), e os arquivos são a fonte da verdade (`docs/ESPECIFICACAO.md:11`). Se a mesma página estiver aberta no editor do Teia, há duas versões.
- **Pergunta:** Se uma página aberta no Teia for alterada por outro programa, o que deve acontecer?
- **Opções:**
  1. **Recarregar se não houver edição pendente; senão, perguntar** — equilíbrio entre segurança e conveniência
  2. **Sempre recarregar a versão do disco** — simples; pode perder o que estava sendo digitado
  3. **Manter a versão do Teia e sobrescrever** — nunca perde a digitação, mas apaga a mudança externa
- **Recomendação:** Recarregar se não houver edição pendente; senão, perguntar — nenhuma das duas versões se perde em silêncio.
- **Se não respondida:** CA-05 de mudanças externas fica sem resultado esperado.

## Q-008 — Tipos de bloco do editor no M1

**✅ Respondida em 2026-12-12 → AD-016:** Básico + tabelas e imagens. Onde guardar as imagens → ver Q-031.

- **Prioridade:** bloqueante
- **Rótulo:** Blocos
- **Afeta:** features/editor-de-pagina/spec.md › RF-02, CA-02
- **Contexto:** A especificação pede "editor em blocos estilo Notion salvando em Markdown" (`docs/ESPECIFICACAO.md:64`), sem listar os blocos.
- **Pergunta:** Quais tipos de bloco o editor precisa ter na primeira versão?
- **Opções:**
  1. **Básico** — parágrafo, títulos, listas, lista de tarefas, citação, código e links
  2. **Básico + tabelas e imagens** — mais completo; imagens dependem da pasta de arquivos (M4)
  3. **Mínimo** — parágrafo, títulos e listas
- **Recomendação:** Básico — cobre o uso comum e tudo tem equivalente direto em Markdown.
- **Se não respondida:** os critérios de aceite do editor ficam incompletos.

---

# Importantes

## Q-037 — Tipo das linhas criadas na base no M1

**✅ Respondida em 2026-12-25 → AD-046:** A nova linha pergunta o tipo; `tipo` travado até o M2 (recomendação aceita).

- **Prioridade:** importante
- **Rótulo:** Tipo linha
- **Afeta:** features/base-de-dados/spec.md › RF-07, RF-09, CA-07; features/editor-de-pagina/spec.md › RN-05
- **Contexto:** AD-037 (Q-034): tarefas isoladas e partes nascem pelo botão de nova linha da base. AD-011 (Q-003) libera todas as células para edição, inclusive `tipo`. Mas transformar tarefa em parte estava previsto só para o M2, junto com o Kanban (`docs/ROADMAP.md:23`), e uma parte sem Kanban fica incompleta no M1.
- **Pergunta:** No M1, como se define se uma linha nova da base é tarefa ou parte?
- **Opções:**
  1. **A nova linha pergunta o tipo; a coluna `tipo` fica bloqueada até o M2** — partes existem no M1, mas só mudam de tipo no M2
  2. **Coluna `tipo` editável já no M1** — tarefa vira parte a qualquer momento; o Kanban dela só aparece no M2
  3. **No M1 a nova linha é sempre tarefa** — partes só no M2
- **Recomendação:** A nova linha pergunta o tipo; `tipo` bloqueado até o M2 — atende AD-037 sem antecipar a transformação de tarefa em parte.
- **Se não respondida:** segue a recomendação como suposição.

## Q-035 — Converter arquivo em página: tipo e ligação

**✅ Respondida em 2026-12-12 → AD-038:** Deduz pela pasta e pede confirmação (recomendação aceita).

- **Prioridade:** importante
- **Rótulo:** Conversão
- **Afeta:** features/leitura-de-paginas/spec.md › RF-07, CA-13
- **Contexto:** AD-022 (Q-014): o app oferece converter um `.md` sem cabeçalho em página. Toda página precisa de `id`, `tipo` e, se não for primária, `projeto` e `pai` (`docs/ESPECIFICACAO.md:48-53`). A pasta do arquivo já sugere o tipo (`partes/`, `tarefas/`, `docs/ESPECIFICACAO.md:74-75`).
- **Pergunta:** Ao converter um arquivo em página, como o app define tipo, projeto e pai?
- **Opções:**
  1. **Deduz pela pasta e pede confirmação** — `tarefas/` vira tarefa isolada, `partes/` vira parte, ambas ligadas à primária do projeto
  2. **Pergunta tudo a cada arquivo**
  3. **Converte sempre como tarefa isolada do projeto da pasta**
- **Recomendação:** Deduz pela pasta e pede confirmação — rápido para muitos arquivos e sem surpresa.
- **Se não respondida:** a conversão fica sem regra e não entra nos critérios de aceite.

## Q-036 — Valor fora da lista vindo de fora do app

**✅ Respondida em 2026-12-12 → AD-039:** Aceitar e incluir na lista (recomendação aceita).

- **Prioridade:** importante
- **Rótulo:** Valor novo
- **Afeta:** features/leitura-de-paginas/spec.md › RN-04, CA-12
- **Contexto:** AD-010 (Q-002): status e prioridade usam listas editáveis por workspace. Um arquivo editado fora do app pode trazer um valor que não está na lista (ex.: `prioridade: Urgente`).
- **Pergunta:** O que fazer quando uma página traz um valor que não está na lista?
- **Opções:**
  1. **Aceitar e incluir na lista** — nada se perde; a lista cresce sozinha
  2. **Aceitar e destacar** — o valor aparece marcado até você incluí-lo ou trocá-lo
  3. **Tratar a página como problema**
- **Recomendação:** Aceitar e incluir na lista — os arquivos são a fonte da verdade (AD-002).
- **Se não respondida:** o valor é aceito e exibido como está, sem entrar na lista.

## Q-009 — Qual especificação vale

**✅ Respondida em 2026-12-12 → AD-017:** A pasta `.specs/` (recomendação aceita).

- **Prioridade:** importante
- **Rótulo:** Fonte spec
- **Afeta:** project/PROJECT.md › Fonte da especificação; project/STATE.md › Decisões; codebase/INTEGRATIONS.md › Documentos externos; codebase/CONCERNS.md › C-03
- **Contexto:** `docs/ESPECIFICACAO.md` diz ser cópia de um "documento vivo" no Claude (`docs/ESPECIFICACAO.md:3`). Esse documento e o canvas de telas (`README.md:5-6`) estão em outra conta e não puderam ser lidos. As decisões AD-002 a AD-008 vêm da cópia.
- **Pergunta:** Daqui para frente, qual é a fonte oficial da especificação?
- **Opções:**
  1. **A pasta `.specs/`** — `docs/ESPECIFICACAO.md` vira histórico; os links externos saem do README
  2. **`docs/ESPECIFICACAO.md`** — `.specs/` complementa
  3. **O documento no Claude** — será preciso compartilhá-lo com esta conta e conferir divergências
- **Recomendação:** A pasta `.specs/` — fica no repositório, versionada e acessível.
- **Se não respondida:** `.specs/` segue tratando `docs/ESPECIFICACAO.md` como fonte, com risco de estar desatualizada.

## Q-010 — Problema atual e objetivo do Teia

**✅ Respondida em 2026-12-12 → AD-018:** Notion e Obsidian, principalmente.

- **Prioridade:** importante
- **Rótulo:** Problema
- **Afeta:** project/PROJECT.md › Problema, Objetivos
- **Contexto:** O repositório cita Notion, Obsidian e VS Code como referências (`docs/ESPECIFICACAO.md:36-40`), mas não diz o que é usado hoje nem como saber se o Teia deu certo.
- **Pergunta:** O que o Teia vai substituir no seu dia a dia?
- **Opções:**
  1. **Notion** — principal dor: dados presos num serviço online
  2. **Obsidian** — principal dor: falta de Kanban e base de dados integrados
  3. **Combinação de ferramentas** — principal dor: informação espalhada
  4. **Planilhas ou papel**
- **Se não respondida:** PROJECT.md fica sem problema e objetivos mensuráveis; o trabalho segue.

## Q-011 — Responsável e identidade do app

**✅ Respondida em 2026-12-12 → AD-019:** O responsável é o dono da conta `henrodrigues` no GitHub; autoria e identificador passam a usar esse usuário.

- **Prioridade:** importante
- **Rótulo:** Responsável
- **Afeta:** project/PROJECT.md › Partes interessadas; codebase/CONCERNS.md › C-04
- **Contexto:** O projeto foi iniciado por "Alexandre" (`src-tauri/Cargo.toml:5`) com o identificador `br.alexandre.teia` (`src-tauri/tauri.conf.json:5`) e passou para outra conta em 2026-12-12. Trocar o identificador depois que o app estiver em uso muda onde o Windows guarda os dados do app.
- **Pergunta:** Quem é o responsável pelo projeto agora, e o identificador do app deve mudar?
- **Opções:**
  1. **Você é o responsável; trocar autoria e identificador agora** — antes de haver dados de uso
  2. **Você é o responsável; manter o identificador** — evita mudança, mas fica o nome anterior
  3. **Responsabilidade compartilhada com o autor original** — ambos validam as entregas
- **Recomendação:** Você é o responsável; trocar agora — o custo é zero enquanto ninguém usa o app.
- **Se não respondida:** autoria e identificador ficam como estão.

## Q-012 — Sistemas operacionais

**✅ Respondida em 2026-12-12 → AD-020:** Só Windows (recomendação aceita).

- **Prioridade:** importante
- **Rótulo:** Plataformas
- **Afeta:** project/PROJECT.md › Restrições; codebase/STACK.md › Plataformas-alvo
- **Contexto:** O empacotamento aceita todos os sistemas (`src-tauri/tauri.conf.json:28`), mas o README e o CI tratam só do Windows (`README.md:15`, `.github/workflows/ci.yml:10`).
- **Pergunta:** Em quais sistemas o Teia precisa funcionar?
- **Opções:**
  1. **Só Windows** — menos testes e builds
  2. **Windows e macOS**
  3. **Windows, macOS e Linux**
- **Recomendação:** Só Windows — é o computador do uso pessoal descrito na especificação; outros sistemas podem entrar depois.
- **Se não respondida:** segue só Windows.

## Q-013 — Volume de páginas e tempos aceitáveis

**✅ Respondida em 2026-12-12 → AD-021:** Até 5.000 páginas: abrir em até 3 s e refletir mudança externa em até 2 s (recomendação aceita).

- **Prioridade:** importante
- **Rótulo:** Desempenho
- **Afeta:** features/mudancas-externas/spec.md › RF-04, CA-06; codebase/CONCERNS.md › C-14
- **Contexto:** Hoje o app lê todas as páginas inteiras a cada abertura (`src-tauri/src/workspace.rs:95-97`). O índice planejado (`docs/ROADMAP.md:10`) só se justifica com um alvo de volume e tempo.
- **Pergunta:** Quantas páginas um workspace seu deve ter daqui a um ano?
- **Opções:**
  1. **Até 500** — alvo: abrir em até 1 s e refletir mudança externa em até 2 s
  2. **Até 5.000** — alvo: abrir em até 3 s e refletir mudança externa em até 2 s
  3. **Mais de 5.000**
- **Recomendação:** Até 5.000 — margem confortável para uso pessoal.
- **Se não respondida:** CA-06 de mudanças externas fica sem número.

## Q-014 — Arquivos Markdown com problema

**✅ Respondida em 2026-12-12 → AD-022:** Avisar e oferecer conversão. Como definir tipo e ligação na conversão → ver Q-035.

- **Prioridade:** importante
- **Rótulo:** Avisos
- **Afeta:** features/leitura-de-paginas/spec.md › RF-05; codebase/CONCERNS.md › C-07
- **Contexto:** Hoje, um `.md` sem cabeçalho válido vira aviso e aparece como "N com problema" no topo (`src-tauri/src/workspace.rs:98-101`, `src/App.tsx:59-66`). Mas uma pasta sem permissão de leitura derruba a abertura inteira (`src-tauri/src/workspace.rs:85`). Notas soltas sem cabeçalho podem ser comuns.
- **Pergunta:** Como o app deve tratar arquivos Markdown que não são páginas válidas?
- **Opções:**
  1. **Avisar e listar** — com o motivo de cada um; pastas sem permissão também viram aviso
  2. **Avisar e oferecer conversão** — o app pode adicionar um cabeçalho e transformar em página
  3. **Ignorar em silêncio**
- **Recomendação:** Avisar e listar — mantém o comportamento atual e estende às pastas.
- **Se não respondida:** segue o comportamento atual.

## Q-015 — Duas páginas com o mesmo id

**✅ Respondida em 2026-12-12 → AD-023:** Gerar id novo para a mais recente e avisar (recomendação aceita).

- **Prioridade:** importante
- **Rótulo:** ID duplicado
- **Afeta:** features/leitura-de-paginas/spec.md › RN-05, CA-11; codebase/CONCERNS.md › C-11
- **Contexto:** O `id` é a identidade da página (`docs/ESPECIFICACAO.md:50`). Copiar um arquivo fora do app gera duas páginas com o mesmo `id`. O código atual não verifica isso.
- **Pergunta:** O que fazer quando duas páginas têm o mesmo id?
- **Opções:**
  1. **Gerar id novo para a mais recente e avisar** — resolve sozinho, altera um arquivo
  2. **Marcar as duas como problema** — nada é alterado; você resolve à mão
  3. **Usar a primeira encontrada e ignorar a outra**
- **Recomendação:** Gerar id novo para a mais recente e avisar — copiar um arquivo é o caso mais comum e não deve travar nada.
- **Se não respondida:** CA-11 de leitura fica sem resultado esperado.

## Q-016 — Página primária sem a propriedade projeto

**✅ Respondida em 2026-12-12 → AD-024:** Não; o projeto é a própria primária (recomendação aceita).

- **Prioridade:** importante
- **Rótulo:** Primária
- **Afeta:** features/leitura-de-paginas/spec.md › RF-06, CA-06; codebase/CONCERNS.md › C-11
- **Contexto:** O exemplo da especificação é de uma tarefa (`docs/ESPECIFICACAO.md:48-61`). Não está dito se a primária leva `projeto`. O código atual assume que, sem `projeto`, a primária é o próprio projeto e usa seu `id` (`src-tauri/src/workspace.rs:116-120`).
- **Pergunta:** A página primária precisa ter a propriedade `projeto`?
- **Opções:**
  1. **Não; o projeto é a própria primária** — comportamento atual
  2. **Sim, apontando para o próprio id** — todos os arquivos ficam iguais
- **Recomendação:** Não; o projeto é a própria primária — evita informação repetida.
- **Se não respondida:** segue o comportamento atual.

## Q-017 — De onde vem o título da página

**✅ Respondida em 2026-12-12 → AD-025:** Sempre o nome do arquivo. Conflita com Q-006 → ver Q-030.

- **Prioridade:** importante
- **Rótulo:** Título
- **Afeta:** features/leitura-de-paginas/spec.md › RF-04, CA-04; features/criar-projeto/spec.md › RF-03; codebase/CONCERNS.md › C-11
- **Contexto:** No exemplo, o título é a linha `# Revisar roteiro` logo após o cabeçalho (`docs/ESPECIFICACAO.md:61`). O código atual usa o primeiro título `# ` e, se não houver, o nome do arquivo (`src-tauri/src/workspace.rs:121-127`).
- **Pergunta:** De onde o app deve tirar o título da página?
- **Opções:**
  1. **Primeiro título `#` do texto; sem ele, o nome do arquivo** — comportamento atual
  2. **Propriedade `titulo` no cabeçalho** — explícito, mas foge do exemplo
  3. **Sempre o nome do arquivo** — como no Obsidian
- **Recomendação:** Primeiro título `#`; sem ele, o nome do arquivo — segue o exemplo da especificação.
- **Se não respondida:** segue o comportamento atual.

## Q-018 — Quando o editor grava

**✅ Respondida em 2026-12-12 → AD-026:** Automaticamente, após uma pausa curta (recomendação aceita).

- **Prioridade:** importante
- **Rótulo:** Salvamento
- **Afeta:** features/editor-de-pagina/spec.md › RF-05, CA-06
- **Contexto:** A sincronização com o git é automática, "após alguns minutos sem edição" (`docs/ESPECIFICACAO.md:89`), mas não há regra para gravar no disco.
- **Pergunta:** Quando o editor deve gravar o arquivo?
- **Opções:**
  1. **Automaticamente, após uma pausa curta na digitação** — como Notion e Obsidian
  2. **Só ao salvar (Ctrl+S)** — controle total, risco de perder edição
- **Recomendação:** Automaticamente, após uma pausa curta — combina com a sincronização automática.
- **Se não respondida:** CA-06 do editor fica sem gatilho.

## Q-019 — Reabrir o último workspace

**✅ Respondida em 2026-12-12 → AD-027:** Não reabrir sozinho; mostrar tela inicial com o último workspace para escolher.

- **Prioridade:** importante
- **Rótulo:** Reabrir
- **Afeta:** features/abrir-workspace/spec.md › RF-03, CA-04
- **Contexto:** O código atual reabre sozinho o último workspace ao iniciar (`src/App.tsx:42-46`), seguindo a comparação com o VS Code (`docs/ESPECIFICACAO.md:7`). Foi uma suposição, não uma decisão registrada.
- **Pergunta:** Ao iniciar, o app deve reabrir sozinho o último workspace?
- **Opções:**
  1. **Sim** — comportamento atual
  2. **Não; mostrar uma tela inicial com o último workspace para escolher**
- **Recomendação:** Sim — é o uso de um workspace só, num computador só.
- **Se não respondida:** segue o comportamento atual.

## Q-020 — Alcance da busca na base de dados

**✅ Respondida em 2026-12-12 → AD-028:** Título e propriedades (recomendação aceita).

- **Prioridade:** importante
- **Rótulo:** Busca
- **Afeta:** features/base-de-dados/spec.md › RF-06, CA-06
- **Contexto:** O roadmap prevê busca na base de dados (`docs/ROADMAP.md:20`), sem dizer onde ela procura.
- **Pergunta:** A busca da base de dados procura em quê?
- **Opções:**
  1. **Título e propriedades**
  2. **Título, propriedades e texto da página** — mais completo, pode ficar mais lento
  3. **Só título**
- **Recomendação:** Título e propriedades — cobre o uso da grade; busca no texto pode ser uma busca geral depois.
- **Se não respondida:** CA-06 da base fica sem resultado exato.

## Q-021 — Tipo da página criada pelo botão "Nova"

**✅ Respondida em 2026-12-12 → AD-029:** Um botão "Criar novo" cria uma nova base de dados por meio de um painel de perguntas; nova tarefa é criada por um botão dentro do Kanban. Desdobramentos → ver Q-032, Q-033, Q-034.

- **Prioridade:** importante
- **Rótulo:** Botão Nova
- **Afeta:** features/base-de-dados/spec.md › RF-07, CA-07
- **Contexto:** A base de dados tem partes e tarefas isoladas (`docs/ESPECIFICACAO.md:38`). Partes com Kanban só chegam no M2 (`docs/ROADMAP.md:22-25`).
- **Pergunta:** Que tipo de página o botão "Nova" da base de dados cria?
- **Opções:**
  1. **Sempre tarefa** — no M2 ela pode virar parte
  2. **Perguntar a cada vez** — parte ou tarefa
- **Recomendação:** Sempre tarefa — a especificação já prevê que tarefa vira parte a qualquer momento (`docs/ESPECIFICACAO.md:30`).
- **Se não respondida:** CA-07 da base fica sem o tipo esperado.

---

## Q-038 — Pasta de projeto copiada inteira

**✅ Respondida em 2026-12-23 → AD-042:** Manter como está (opção 2), por enquanto: o responsável não precisa duplicar projetos agora. O app não consegue impedir a cópia feita no Windows.

- **Prioridade:** importante
- **Rótulo:** Cópia projeto
- **Afeta:** features/leitura-de-paginas/spec.md › RN-05; codebase/CONCERNS.md › C-19
- **Contexto:** AD-023 dá `id` novo à cópia mais recente de cada página repetida. Se o usuário copiar a pasta de um projeto inteiro, a primária da cópia ganha `id` novo, mas as partes e tarefas da cópia também ganham `id` novo e continuam com `pai` e `projeto` apontando para a primária **original**. Resultado: as linhas da cópia aparecem na base de dados do projeto original.
- **Pergunta:** Quando uma pasta de projeto inteira é copiada, o que o app deve fazer com as ligações das páginas copiadas?
- **Opções:**
  1. **Religar à nova primária** — páginas da pasta copiada passam a apontar para os `id` novos da própria cópia; vira um projeto independente
  2. **Manter como está e avisar** — as ligações continuam no original; você ajusta à mão
  3. **Tratar a pasta copiada como problema** — nada é alterado até você decidir
- **Recomendação:** Religar à nova primária — é o que se espera ao duplicar um projeto.
- **Se não respondida:** segue a opção 2 (comportamento atual), com aviso por arquivo.

---

## Q-039 — Converter arquivo fora de `tarefas/` e `partes/`

**✅ Respondida em 2026-12-19 → AD-041:** Perguntar o tipo (recomendação aceita), com a escolha feita no painel de problemas, onde todo arquivo solto fica listado.

- **Prioridade:** importante
- **Rótulo:** Conversão
- **Afeta:** features/leitura-de-paginas/spec.md › RF-07
- **Contexto:** AD-038 deduz o tipo pela pasta: `tarefas/` → tarefa, `partes/` → parte, `_projeto.md` → primária. Um arquivo sem cabeçalho solto direto na pasta do projeto (`projetos/video/Ideias.md`), na raiz de `projetos/` ou numa subpasta de `tarefas/` não tem tipo deduzível.
- **Pergunta:** O que o app deve fazer com esses arquivos?
- **Opções:**
  1. **Não oferecer conversão** — continuam como problema, com o motivo "a pasta não indica o tipo"; você move o arquivo para `tarefas/` ou `partes/` e reabre
  2. **Perguntar o tipo** — o app oferece a conversão e você escolhe tarefa ou parte
  3. **Converter como tarefa** — padrão tarefa, ligada à primária do projeto
- **Recomendação:** Perguntar o tipo — resolve sem mover arquivos, e o arquivo fica onde você o colocou.
- **Se não respondida:** segue a opção 1 (comportamento implementado na fase 4).

---

# Importantes (M2)

## Q-040 — Pasta do arquivo quando a tarefa vira parte

**✅ Respondida em 2026-12-25 → AD-049:** Mover para `partes/` (recomendação aceita).

- **Prioridade:** importante
- **Rótulo:** Pasta parte
- **Afeta:** features/marcar-parte-tarefa/spec.md › RF-04, RN-03
- **Contexto:** A conversão de arquivos deduz o tipo pela pasta (AD-038): `tarefas/` → tarefa, `partes/` → parte. Quando uma tarefa vira parte (`docs/ESPECIFICACAO.md:30`), o campo `tipo` muda, mas o arquivo continua em `tarefas/`.
- **Pergunta:** Quando uma tarefa vira parte, o arquivo deve sair de `tarefas/` e ir para `partes/`?
- **Opções:**
  1. **Sim, mover** — a pasta continua indicando o tipo; o `id` não muda, então as ligações continuam
  2. **Não, deixar onde está** — só o campo `tipo` muda
- **Recomendação:** Mover — mantém a regra de AD-038 e a pasta legível fora do app.

## Q-041 — Colunas personalizadas com as colunas vindas do status

**✅ Respondida em 2026-12-26 → AD-051:** Cada parte escolhe e ordena seus valores de status (recomendação aceita).

- **Prioridade:** importante (trava a fase 4 da atividade "Kanban da parte")
- **Rótulo:** Colunas
- **Afeta:** features/kanban-da-parte/spec.md › RF-08, CA-09
- **Contexto:** AD-048 fez as colunas do Kanban virem da lista de status, que é uma só para o workspace (AD-045). Mas toda parte deve ter colunas personalizadas (`docs/ESPECIFICACAO.md:29`), e a especificação original guarda `colunas: [...]` em cada parte (`docs/ESPECIFICACAO.md:63`).
- **Pergunta:** Como personalizar as colunas de uma parte, se elas são valores de status?
- **Opções:**
  1. **Cada parte escolhe e ordena seus valores de status** — a parte guarda `colunas: [...]`; criar uma coluna nova inclui o valor na lista de status (AD-010)
  2. **Editar colunas = editar a lista de status** — todas as partes têm as mesmas colunas
  3. **Colunas independentes do status** — volta a propriedade `coluna` da especificação original; revisa AD-048
- **Recomendação:** Cada parte escolhe e ordena seus valores de status — personaliza por parte sem separar Kanban e status.
- **Se não respondida:** a fase 4 não começa.

## Q-042 — Excluir página: Lixeira ou apagar de vez

**✅ Respondida em 2026-12-26 → AD-053:** Lixeira do Windows (recomendação aceita).

- **Prioridade:** importante
- **Rótulo:** Lixeira
- **Afeta:** features/excluir-parte/spec.md › RF-04
- **Contexto:** AD-052 define o que acontece com o que está dentro de uma parte excluída, mas não o que acontece com o arquivo da própria parte.
- **Pergunta:** Excluir uma página deve mandar o arquivo para a Lixeira do Windows ou apagar de vez?
- **Opções:**
  1. **Lixeira do Windows** — dá para restaurar por lá
  2. **Apagar de vez** — o arquivo some do disco
- **Recomendação:** Lixeira — um engano tem volta sem nada a mais no app.

---

# Podem esperar

## Q-022 — Página em duas partes ou dois projetos

**✅ Respondida em 2026-12-12 → AD-030:** Referência (recomendação aceita).

- **Prioridade:** pode esperar
- **Rótulo:** Multi-pai
- **Afeta:** project/ROADMAP.md › Sem marco definido; project/STATE.md › Ideias adiadas
- **Contexto:** "Permitido, regra a definir" (`docs/ESPECIFICACAO.md:32`), mas cada nó da teia liga só no nó de origem (`docs/ESPECIFICACAO.md:31`) e cada página tem um só `pai`.
- **Pergunta:** Como uma página deve aparecer em mais de uma parte ou projeto?
- **Opções:**
  1. **Referência** — a página tem um pai, e outras partes mostram um atalho para ela
  2. **Vários pais** — `pai` vira lista; muda o modelo e a teia
  3. **Não permitir por enquanto**
- **Recomendação:** Referência — não quebra a regra de uma ligação por nó.
- **Se não respondida:** fica fora do M1 a M5.

## Q-023 — Objetivos no app

- **Prioridade:** pode esperar
- **Rótulo:** Objetivos
- **Afeta:** project/PROJECT.md › Fora do escopo; project/ROADMAP.md › Sem marco definido; project/STATE.md › Ideias adiadas
- **Contexto:** "Objetivos ficam de fora por ora" (`docs/ESPECIFICACAO.md:10`); "onde e como os objetivos entram no app" está em aberto (`docs/ROADMAP.md:41`).
- **Pergunta:** Em que marco os objetivos devem entrar?
- **Opções:**
  1. **Depois do M5** — reavaliar com o app em uso
  2. **Junto com a teia (M3)**
- **Se não respondida:** ficam fora.

## Q-024 — Excluir uma parte

**✅ Respondida em 2026-12-26 → AD-052:** Sobe um nível (opção 1).

- **Prioridade:** pode esperar
- **Rótulo:** Exclusão
- **Afeta:** project/ROADMAP.md › excluir-parte
- **Contexto:** "Parte continua parte até ser excluída" (`docs/ESPECIFICACAO.md:30`), sem dizer o que acontece com tarefas, subpartes e a pasta de arquivos.
- **Pergunta:** Ao excluir uma parte, o que acontece com o que está dentro dela?
- **Opções:**
  1. **Sobe um nível** — tarefas e subpartes passam para a parte de cima
  2. **Exclui tudo junto, com confirmação**
  3. **Só permite excluir parte vazia**
- **Se não respondida:** trava o M2.

## Q-025 — Colunas padrão do Kanban

**✅ Respondida em 2026-12-25 → AD-048:** Iguais aos valores de status (opção 2); arrastar o cartão muda o `status` da tarefa.

- **Prioridade:** pode esperar
- **Rótulo:** Kanban
- **Afeta:** project/ROADMAP.md › kanban-da-parte
- **Contexto:** Colunas padrão em aberto (`docs/ROADMAP.md:43`). O exemplo usa "Em andamento" (`docs/ESPECIFICACAO.md:54`).
- **Pergunta:** Com quais colunas o Kanban de uma parte nova deve começar?
- **Opções:**
  1. **A fazer / Em andamento / Concluído**
  2. **Iguais aos valores de status** (ver Q-002)
  3. **Nenhuma; você cria as colunas**
- **Se não respondida:** trava o M2.

## Q-026 — Sincronização com git

- **Prioridade:** pode esperar
- **Rótulo:** Sync git
- **Afeta:** project/ROADMAP.md › sincronizacao-git
- **Contexto:** "Commit e envio automáticos após alguns minutos sem edição" para um repositório privado (`docs/ESPECIFICACAO.md:89`), sem definir o tempo nem o serviço.
- **Pergunta:** Quantos minutos sem edição antes do commit automático?
- **Opções:**
  1. **2 minutos**
  2. **5 minutos**
  3. **Configurável pelo usuário**
- **Se não respondida:** trava o M5.

## Q-027 — Serviço de drive para a mídia

**✅ Respondida em 2026-12-12 → AD-031:** Pasta sincronizada pelo próprio cliente do serviço (recomendação aceita).

- **Prioridade:** pode esperar
- **Rótulo:** Drive
- **Afeta:** project/ROADMAP.md › sincronizacao-midia; codebase/INTEGRATIONS.md › Planejadas
- **Contexto:** "Serviço a definir" (`docs/ESPECIFICACAO.md:90`, `docs/ROADMAP.md:46`).
- **Pergunta:** Qual serviço de nuvem deve guardar os arquivos de mídia?
- **Opções:**
  1. **Google Drive**
  2. **OneDrive** — já integrado ao Windows
  3. **Pasta sincronizada pelo próprio cliente do serviço** — o Teia não integra nada
- **Recomendação:** Pasta sincronizada pelo cliente do serviço — sem integração para manter, funciona com qualquer drive.
- **Se não respondida:** trava o M5.

## Q-028 — Padrão de mensagens de commit

- **Prioridade:** pode esperar
- **Rótulo:** Commits
- **Afeta:** codebase/CONVENTIONS.md › Commits
- **Contexto:** Só há um commit, com frase descritiva em português (`8381581`). Um segundo commit, "first commit", foi desfeito antes do primeiro push. O fluxo de trabalho usa, por enquanto, frase descritiva no imperativo (`.specs/FLUXO_DE_TRABALHO.md` §5).
- **Pergunta:** Qual padrão as mensagens de commit devem seguir?
- **Opções:**
  1. **Frase descritiva em português** — como o primeiro commit
  2. **Conventional Commits em português** (`feat: …`, `fix: …`)
- **Se não respondida:** frase descritiva em português.

## Q-029 — Prazo e orçamento

- **Prioridade:** pode esperar
- **Rótulo:** Prazo
- **Afeta:** project/PROJECT.md › Restrições
- **Contexto:** Nenhum documento cita prazo ou orçamento.
- **Pergunta:** Existe uma data-alvo para o M1?
- **Opções:**
  1. **Sem prazo** — projeto pessoal, no ritmo possível
  2. **Data definida** — informe a data
- **Se não respondida:** sem prazo.
