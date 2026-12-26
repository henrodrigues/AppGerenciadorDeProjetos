# Marcar parte / tarefa

## Contexto
Um campo da própria página define se ela é parte ou tarefa (`docs/ESPECIFICACAO.md:15`). Tarefa pode virar parte a qualquer momento; parte continua parte até ser excluída (`docs/ESPECIFICACAO.md:30`). No M1 a coluna `tipo` ficou travada (AD-046); no M2 ela destrava para essa única mudança. O arquivo acompanha o tipo e vai de `tarefas/` para `partes/` (AD-049), como na conversão de arquivos (AD-038).

Status: existente (atividade "Kanban da parte", #35, PR #40).

## Usuários envolvidos
Usuário único.

## Requisitos funcionais
- RF-01 — Na base de dados, a célula Tipo de uma tarefa isolada deve oferecer "virar parte".
- RF-02 — No painel de propriedades da página, uma tarefa isolada deve oferecer a mesma ação.
- RF-03 — Antes de mudar, o app pede confirmação, porque a mudança não volta atrás (RN-01).
- RF-04 — Ao confirmar, o sistema grava `tipo: parte` e move o arquivo de `tarefas/` para `partes/` do mesmo projeto (AD-049).
- RF-05 — A página que estava aberta no editor continua aberta no caminho novo.

## Regras de negócio
- RN-01 — Parte não volta a ser tarefa (`docs/ESPECIFICACAO.md:30`); a célula Tipo de uma parte continua travada.
- RN-02 — O `id`, o `pai`, o `projeto`, as demais propriedades e o corpo não mudam; só `tipo` e a pasta.
- RN-03 — Se já existir uma parte com o mesmo nome em `partes/`, nada muda e o app explica o motivo (nenhum arquivo é sobrescrito).
- RN-04 — Só tarefas isoladas (filhas diretas da primária) viram parte nesta funcionalidade. Tarefa dentro de uma parte vira parte terciária, assunto de `parte-aninhada` (AD-054).
- RN-05 — A pasta de mídia da parte (`arquivos/<projeto>/<parte>/`) não é criada aqui; é de `pasta-da-parte` (M4).

## Critérios de aceite
- CA-01 (RF-01, RF-04) — Dada a tarefa isolada "Gravar entrevista" em `tarefas/`, quando o usuário escolhe "virar parte" na célula Tipo e confirma, então o arquivo passa a estar em `partes/` com `tipo: parte` e a linha mostra ◆ Parte.
- CA-02 (RN-02) — Depois do CA-01, o `id`, o `pai`, o `projeto`, as outras propriedades e o corpo do arquivo são os mesmos de antes.
- CA-03 (RF-03) — Dada a confirmação aberta, quando o usuário cancela, então nenhum arquivo muda.
- CA-04 (RN-01) — Dada uma parte, quando aparece na grade ou no painel, então o tipo não pode ser mudado.
- CA-05 (RN-03) — Dadas a tarefa "Montagem" em `tarefas/` e uma parte "Montagem" em `partes/`, quando o usuário tenta transformar a tarefa em parte, então aparece uma mensagem e nenhum arquivo muda.
- CA-06 (RF-02, RF-05) — Dada a tarefa aberta na aba Página, quando ela vira parte pelo painel, então a página continua aberta e o painel mostra o tipo Parte.
