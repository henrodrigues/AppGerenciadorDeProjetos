# Leitura de páginas

## Contexto
Cada página é um arquivo Markdown com um cabeçalho de propriedades (frontmatter), como no Obsidian (`docs/ESPECIFICACAO.md:44-64`). Base de dados, Kanban e teia são calculados a partir dessas propriedades (`docs/ESPECIFICACAO.md:46`). Ler as páginas corretamente é a base de todas as visualizações.

Status: existente. As listas de valores (RN-04, AD-010, AD-039) entraram na atividade "Editor de página" (PR #23). IDs repetidos, pastas sem permissão e conversão de arquivos entraram nos PRs #7 e #9 (atividade "Completar a Etapa 1").

## Usuários envolvidos
Usuário único. Indiretamente, qualquer ferramenta externa que edite os mesmos arquivos.

## Requisitos funcionais
- RF-01 — Ao abrir um workspace, o sistema deve encontrar todas as páginas da pasta de projetos, em qualquer profundidade de subpastas.
- RF-02 — O sistema deve ignorar pastas e arquivos ocultos (nome começando com ponto) e arquivos que não sejam Markdown.
- RF-03 — O sistema deve ler de cada página as propriedades: `id`, `tipo`, `pai`, `projeto`, `coluna`, `status`, `prazo`, `prioridade`, `criado`, `tags` e, em partes, `colunas` (`docs/ESPECIFICACAO.md:48-64`).
- RF-04 — O título da página é o nome do arquivo, sem a extensão (AD-025). O título da página primária, cujo arquivo é sempre `_projeto.md`, é o nome da pasta do projeto (AD-033).
- RF-05 — Um arquivo ou pasta que não puder ser lido não deve impedir a leitura dos demais; o sistema deve listar os que tiveram problema e o motivo de cada um (AD-022).
- RF-06 — A página primária sem a propriedade `projeto` é o próprio projeto (AD-024).
- RF-07 — Para cada arquivo Markdown sem cabeçalho, o sistema deve oferecer convertê-lo em página, adicionando o cabeçalho (AD-022). Tipo, projeto e pai são deduzidos pela pasta (`tarefas/` → tarefa isolada, `partes/` → parte, ambas ligadas à primária do projeto) e o usuário confirma antes de gravar (AD-038). Em outra pasta do projeto, o usuário escolhe entre tarefa e parte, na lista de problemas (AD-041). Fora da pasta de um projeto não há conversão.

## Regras de negócio
- RN-01 — A identidade da página é o `id`; renomear ou mover o arquivo não muda a página (AD-004).
- RN-02 — `tipo` só aceita `primaria`, `parte` ou `tarefa` (`docs/ESPECIFICACAO.md:51`); outro valor torna o arquivo uma página com problema.
- RN-03 — Toda página que não é primária precisa de `projeto` (`docs/ESPECIFICACAO.md:53`).
- RN-04 — `status` e `prioridade` usam as listas de valores do workspace (AD-010). Valor fora da lista, vindo de fora do app, é aceito e incluído na lista (AD-039). Datas (`prazo`, `criado`) no formato AAAA-MM-DD (`docs/ESPECIFICACAO.md:56-58`).
- RN-05 — Se duas páginas tiverem o mesmo `id`, a mais recente recebe um `id` novo, gravado no arquivo, e o usuário é avisado (AD-023). Numa pasta de projeto copiada inteira, vale a mesma regra para cada página; as ligações da cópia continuam no projeto original (AD-042, por enquanto).
- RN-06 — Propriedades que o app não conhece não tornam a página inválida e são preservadas (AD-013).
- RN-07 — Converter um arquivo só acrescenta o cabeçalho; o texto existente fica intacto (AD-013).

## Critérios de aceite
- CA-01 (RF-01) — Dado um workspace com páginas em `projetos/video/` e em `projetos/video/partes/`, quando ele é aberto, então as duas páginas são encontradas.
- CA-02 (RF-02) — Dado um arquivo Markdown dentro de uma pasta oculta e uma imagem na pasta do projeto, quando o workspace é aberto, então nenhum dos dois aparece como página nem como problema.
- CA-03 (RF-03) — Dada uma página com o cabeçalho do exemplo de `docs/ESPECIFICACAO.md:48-61`, quando o workspace é aberto, então todas as propriedades aparecem com os valores do arquivo.
- CA-16 (RF-04) — Dada a primária `projetos/Vídeo institucional/_projeto.md`, quando é lida, então o título é "Vídeo institucional".
- CA-04 (RF-04) — Dada uma tarefa no arquivo `Revisar roteiro.md`, quando é lida, então o título é "Revisar roteiro", mesmo que o texto comece com outro título `#`.
- CA-05 (RF-05) — Dado um workspace com uma página válida e um arquivo Markdown sem cabeçalho, quando é aberto, então a página válida aparece e o arquivo sem cabeçalho é listado como problema com o motivo "sem cabeçalho".
- CA-06 (RF-05) — Dada uma subpasta de `projetos/` sem permissão de leitura, quando o workspace é aberto, então as demais páginas aparecem e a subpasta é listada como problema.
- CA-07 (RF-06) — Dada uma página primária sem `projeto`, quando é lida, então ela é válida e as páginas com `projeto` igual ao seu `id` pertencem a ela.
- CA-08 (RF-07, RN-07) — Dado um arquivo sem cabeçalho listado como problema, quando o usuário aceita convertê-lo, então o arquivo ganha um cabeçalho com `id` novo, o texto anterior continua igual e ele passa a aparecer como página.
- CA-09 (RN-01) — Dada uma página lida, quando o arquivo é renomeado e o workspace é reaberto, então a página tem o mesmo `id` e as mesmas ligações.
- CA-10 (RN-02) — Dada uma página com `tipo: outro`, quando é lida, então é listada como problema, citando o tipo inválido.
- CA-11 (RN-03) — Dada uma página `tipo: tarefa` sem `projeto`, quando é lida, então é listada como problema, citando a falta de `projeto`.
- CA-12 (RN-04) — Dada uma página com `prioridade: Urgente` e "Urgente" fora da lista do workspace, quando é lida, então ela é válida, mostra "Urgente" e "Urgente" passa a fazer parte da lista.
- CA-13 (RF-07) — Dado um arquivo sem cabeçalho em `projetos/video/tarefas/`, quando o usuário pede a conversão, então o app propõe tarefa isolada do projeto `video`, ligada à primária, e só grava depois da confirmação.
- CA-14 (RN-05) — Dada uma página copiada fora do app (dois arquivos com o mesmo `id`), quando o workspace é aberto, então a cópia mais recente recebe `id` novo no arquivo, as duas aparecem como páginas e o usuário vê um aviso.
- CA-15 (RN-06) — Dada uma página válida com uma propriedade extra `autor: Ana`, quando é lida, então ela aparece normalmente e `autor: Ana` continua no arquivo.

## Fora do escopo
- Ler a pasta de arquivos de mídia (M4).
- Corrigir automaticamente páginas com cabeçalho inválido (só arquivos sem cabeçalho são convertidos).

## Pendências
Nenhuma.
