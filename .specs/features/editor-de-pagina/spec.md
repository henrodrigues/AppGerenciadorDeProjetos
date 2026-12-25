# Editor de página

## Contexto
O conteúdo das páginas é editado em blocos, no estilo do Notion, e salvo em Markdown (`docs/ESPECIFICACAO.md:64`). As propriedades ficam num painel no topo da página (`docs/ROADMAP.md:16`, `src/views/Pagina.tsx:5`). Como o arquivo continua editável fora do app (AD-002), gravar não pode estragar o que outras ferramentas escreveram (AD-013).

Status: existente (atividade "Editor de página", PRs #23, #24 e #25).

## Usuários envolvidos
Usuário único.

## Requisitos funcionais
- RF-01 — O sistema deve abrir qualquer página válida do workspace para edição.
- RF-02 — O sistema deve permitir editar o conteúdo em blocos dos tipos: parágrafo, títulos, listas, lista de tarefas, citação, código, links e tabelas (AD-016).
- RF-03 — O sistema deve permitir inserir imagens na página (AD-016). A imagem é copiada para `arquivos/<projeto>/` e a página aponta para ela (AD-034).
- RF-04 — O sistema deve gravar o conteúdo no próprio arquivo da página, em Markdown legível por outras ferramentas.
- RF-05 — O sistema deve mostrar as propriedades da página num painel no topo e permitir editá-las. `status` e `prioridade` são escolhidos da lista do workspace, e o usuário pode incluir um valor novo na lista (AD-010).
- RF-06 — O sistema deve gravar automaticamente após uma pausa curta na digitação, sem ação do usuário (AD-026).
- RF-07 — Mudar o título renomeia o arquivo, já que o título é o nome do arquivo (AD-025). O novo nome é o título exato, sem os caracteres proibidos no Windows (AD-033).

## Regras de negócio
- RN-01 — O `id` não pode ser editado pelo usuário (AD-004).
- RN-02 — Propriedades e trechos que o editor não reconhece são preservados exatamente como estão (AD-013).
- RN-03 — Trechos não reconhecidos aparecem no editor como blocos não editáveis (AD-013).
- RN-04 — Toda alteração feita no editor vai para o arquivo; não existe cópia que só o app enxerga (AD-002).
- RN-05 — Mudar `tipo` para transformar tarefa em parte fica para o M2 (`docs/ROADMAP.md:23`).
  > Suposição: vale também para a base de dados no M1 (recomendação de Q-037). [PENDENTE: Q-037]
- RN-06 — A duração da pausa antes de gravar é ajustável sem mudar o resto do editor (AD-032).

## Critérios de aceite
- CA-01 (RF-01) — Dada uma página na base de dados, quando o usuário a abre, então vê o título, o conteúdo e o painel de propriedades.
- CA-02 (RF-02) — Dada uma página aberta, quando o usuário cria um bloco de cada tipo de RF-02, então cada bloco aparece formatado e o arquivo mostra o Markdown correspondente.
- CA-03 (RF-03) — Dada uma página aberta, quando o usuário insere uma imagem do computador, então ela aparece na página e uma cópia da imagem fica em `arquivos/<projeto>/`.
- CA-04 (RF-04) — Dada uma página editada no app, quando o arquivo é aberto num editor de texto comum, então o conteúdo está em Markdown legível, com o cabeçalho intacto.
- CA-05 (RF-05) — Dada uma página aberta, quando o usuário muda `prazo` no painel, então o novo valor aparece no cabeçalho do arquivo.
- CA-06 (RF-05) — Dada uma página aberta, quando o usuário digita em `prioridade` um valor que não está na lista e confirma, então o valor é gravado na página e passa a fazer parte da lista do workspace.
- CA-07 (RF-06) — Dada uma página com alterações, quando o usuário para de digitar e a pausa passa, então o arquivo é gravado sem nenhuma ação extra.
- CA-08 (RF-07) — Dada a página `Revisar roteiro.md`, quando o usuário muda o título para "Revisar roteiro final", então o arquivo passa a se chamar `Revisar roteiro final.md` e o `id` continua o mesmo.
- CA-09 (RN-01) — Dada uma página aberta, quando o usuário olha o painel de propriedades, então o `id` não pode ser alterado.
- CA-10 (RN-02, RN-03) — Dada uma página com a propriedade `autor: Ana` e um trecho que o editor não reconhece, quando o usuário edita outro bloco e a página é gravada, então `autor: Ana` e o trecho continuam idênticos no arquivo, e o trecho aparece no editor como bloco não editável.
- CA-11 (RN-04) — Dada uma alteração gravada no app, quando o workspace é reaberto, então a alteração continua lá.
- CA-12 (RN-05) — Dada uma tarefa aberta, quando o usuário olha o campo `tipo`, então não há opção de transformá-la em parte no M1.
- CA-13 (RN-06) — Dado que a pausa antes de gravar foi alterada para outro valor, quando o usuário para de digitar, então o arquivo é gravado após o novo valor.

## Fora do escopo
- Transformar tarefa em parte (M2).
- Anexos que não sejam imagem (M4).
- Histórico de versões (fica com a sincronização git, M5).

## Pendências
- [PENDENTE: Q-037] Tipo editável no M1.
