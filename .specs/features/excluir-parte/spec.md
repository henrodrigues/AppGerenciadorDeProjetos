# Excluir parte

## Contexto
Parte continua parte até ser excluída (`docs/ESPECIFICACAO.md:30`). Ao excluir, o que está dentro sobe um nível (AD-052), e o arquivo da parte vai para a Lixeira do Windows (AD-053).

Status: em desenvolvimento (atividade "Partes aninhadas", #45).

## Usuários envolvidos
Usuário único.

## Requisitos funcionais
- RF-01 — O painel da página de uma parte deve ter a ação "Excluir parte".
- RF-02 — Antes de excluir, o app pede confirmação e diz quantas tarefas e subpartes sobem e para onde.
- RF-03 — Ao confirmar, as filhas diretas da parte passam a ter como `pai` o `pai` da parte excluída (AD-052). Se a parte era secundária, as tarefas viram tarefas isoladas e as subpartes viram partes secundárias.
- RF-04 — O arquivo da parte vai para a Lixeira do Windows (AD-053).

## Regras de negócio
- RN-01 — Só muda o `pai` das filhas diretas; páginas mais abaixo continuam ligadas às suas partes.
- RN-02 — As filhas sobem antes de a parte ir para a Lixeira; se algo falhar no meio, nenhuma página fica ligada a uma parte que não existe, e o app avisa.
- RN-03 — A página primária não se exclui por aqui.
- RN-04 — A pasta de mídia da parte não muda (assunto do M4).

## Critérios de aceite
- CA-01 (RF-02) — Dada a parte "Montagem" com 3 tarefas e 1 subparte, quando o usuário pede para excluir, então a confirmação diz que 3 tarefas e 1 subparte vão para o projeto.
- CA-02 (RF-03, RF-04) — Depois de confirmar o CA-01, o arquivo de "Montagem" está na Lixeira e as 4 páginas têm `pai` = id da primária.
- CA-03 (RN-01) — Dada uma tarefa dentro da subparte de "Montagem", depois do CA-02, então o `pai` dela continua sendo a subparte.
- CA-04 (RF-03) — Dada a subparte "Cortes" (dentro de "Montagem") com 2 tarefas, quando "Cortes" é excluída, então as 2 tarefas passam a ter `pai` = id de "Montagem".
- CA-05 — Dada a confirmação aberta, quando o usuário cancela, então nenhum arquivo muda.
