# Mudanças externas

## Contexto
Os arquivos são a fonte da verdade e podem ser editados fora do app (AD-002). O app precisa perceber essas mudanças sozinho e atualizar tudo (`docs/ESPECIFICACAO.md:82`). Também precisa abrir workspaces grandes rápido, sem depender de dados próprios que possam ficar desatualizados (AD-007).

Status: parcial. RF-01, RF-02 e RF-04 implementados e testados (atividade "Refletir mudanças externas", PRs #14 e #15: `src-tauri/src/vigia.rs`). RF-03 (página aberta no editor) entrou na atividade "Editor de página" (PR #24).

## Usuários envolvidos
Usuário único, editando no Teia e em outras ferramentas (editor de texto, Obsidian, git).

## Requisitos funcionais
- RF-01 — Com um workspace aberto, quando um arquivo de página for criado, alterado ou excluído fora do app, o sistema deve refletir a mudança em todas as telas, sem reabrir o workspace.
- RF-02 — Quando um arquivo de página for renomeado ou movido fora do app, o sistema deve tratá-lo como a mesma página (mesmo `id`), mantendo suas ligações.
- RF-03 — Quando uma página aberta no editor for alterada fora do app: se não houver edição pendente no Teia, o sistema recarrega a versão do disco; se houver, pergunta qual versão manter (AD-015).
- RF-04 — Com até 5.000 páginas, o sistema deve abrir o workspace em até 3 s e refletir uma mudança externa em até 2 s (AD-021).

## Regras de negócio
- RN-01 — Qualquer informação que o app guarde sobre as páginas pode ser apagada e reconstruída a partir dos arquivos, sem perda (AD-007).
- RN-02 — Em caso de divergência entre o que o app guardou e o arquivo, vale o arquivo (AD-002).
- RN-03 — Arquivo alterado de fora que passe a ter problema segue as regras de leitura de páginas (`features/leitura-de-paginas/spec.md`, RF-05).
- RN-04 — Nenhuma das duas versões em conflito é descartada sem o usuário escolher (AD-015).

## Critérios de aceite
- CA-01 (RF-01) — Dado um workspace aberto, quando outro programa cria uma página válida em `projetos/`, então ela aparece no app sem reabrir o workspace.
- CA-02 (RF-01) — Dado um workspace aberto, quando outro programa muda `status` de uma página, então o novo valor aparece no app.
- CA-03 (RF-01) — Dado um workspace aberto, quando outro programa exclui uma página, então ela some de todas as telas.
- CA-04 (RF-02) — Dada uma tarefa ligada a uma parte, quando o arquivo da tarefa é renomeado fora do app, então ela continua ligada à mesma parte.
- CA-05 (RF-03) — Dada uma página aberta no editor sem edição pendente, quando outro programa altera o arquivo, então o editor passa a mostrar a versão do disco.
- CA-06 (RF-03, RN-04) — Dada uma página aberta no editor com edição ainda não gravada, quando outro programa altera o arquivo, então o app pergunta qual versão manter e só grava depois da escolha.
- CA-07 (RF-04) — Dado um workspace com 5.000 páginas, quando é aberto, então as páginas aparecem em até 3 s.
- CA-08 (RF-04) — Dado um workspace com 5.000 páginas aberto, quando outro programa altera uma página, então a mudança aparece no app em até 2 s.
- CA-09 (RN-01) — Dado um workspace já aberto antes, quando os dados internos do app são apagados e o workspace é aberto de novo, então todas as páginas aparecem iguais.
- CA-10 (RN-02) — Dado um valor diferente no arquivo e no que o app guardou, quando o workspace é aberto, então o app mostra o valor do arquivo.
- CA-11 (RN-03) — Dada uma página válida, quando outro programa apaga o cabeçalho dela, então ela passa a ser listada como arquivo com problema.

## Fora do escopo
- Mudanças na pasta de arquivos de mídia (M4).
- Desfazer mudanças feitas fora do app.
- Mesclar automaticamente as duas versões em conflito.

## Pendências
Nenhuma.
