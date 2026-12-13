# Abrir workspace

## Contexto
O Teia trabalha sobre uma pasta comum do computador, aberta como workspace, do mesmo jeito que o VS Code abre uma pasta (`docs/ESPECIFICACAO.md:7`). Tudo o que o app mostra vem dessa pasta. Sem abrir um workspace, nenhuma outra funcionalidade tem dados.

Status: parcial. RF-01, RF-02, RF-03 e RF-05 existem na pasta de trabalho, ainda sem commit (`src/App.tsx:28-43`, `src/views/Inicio.tsx`). Faltam RF-04 (criar a estrutura) e RF-06 verificado.

## Usuários envolvidos
Usuário único, dono do workspace.

## Requisitos funcionais
- RF-01 — O sistema deve permitir escolher uma pasta do computador como workspace, por um seletor de pastas do sistema operacional.
- RF-02 — O sistema deve mostrar, enquanto o workspace estiver aberto, o nome da pasta e quantas páginas foram lidas.
- RF-03 — Ao iniciar, o sistema deve mostrar uma tela inicial com o último workspace usado e a opção de abrir outra pasta; nenhum workspace é aberto sem escolha do usuário (AD-027).
- RF-04 — Ao abrir uma pasta sem a estrutura de workspace, o sistema deve perguntar se pode criá-la; se o usuário confirmar, cria as pastas de projetos, de arquivos e de configurações e abre o workspace (AD-012).
- RF-05 — Se o workspace não puder ser aberto (pasta apagada, sem permissão), o sistema deve informar o motivo e continuar funcionando, permitindo escolher outra pasta.
- RF-06 — O sistema deve permitir trocar de workspace sem reiniciar.

## Regras de negócio
- RN-01 — O workspace é uma pasta comum; o app não exige formato fechado para os dados (AD-002).
- RN-02 — A estrutura de um workspace é a definida em AD-006: `projetos/`, `arquivos/` e `.app/`.
- RN-03 — Cancelar o seletor de pastas, ou recusar a criação da estrutura, não altera o workspace aberto nem cria nada no disco.

## Critérios de aceite
- CA-01 (RF-01) — Dado o app aberto, quando o usuário escolhe "Abrir pasta" e seleciona uma pasta de workspace válida, então o app passa a exibir os dados dessa pasta.
- CA-02 (RN-03) — Dado um workspace aberto, quando o usuário abre o seletor e cancela, então o mesmo workspace continua aberto, sem mensagem de erro.
- CA-03 (RF-02) — Dado um workspace com 3 páginas válidas, quando ele é aberto, então o app mostra o nome da pasta e "3 páginas".
- CA-04 (RF-03) — Dado que o usuário abriu o workspace "A" e fechou o app, quando o app é aberto de novo, então aparece a tela inicial com "A" como último workspace, e "A" só é aberto quando o usuário o escolhe.
- CA-05 (RF-03) — Dado que o app nunca abriu um workspace, quando é iniciado, então a tela inicial mostra só a opção de abrir uma pasta.
- CA-06 (RF-04) — Dada uma pasta vazia, quando o usuário a escolhe e confirma a criação, então surgem nela `projetos/`, `arquivos/` e `.app/`, e o workspace abre com 0 páginas.
- CA-07 (RF-04, RN-03) — Dada uma pasta vazia, quando o usuário a escolhe e recusa a criação, então nada é criado na pasta e o workspace anterior (ou a tela inicial) continua.
- CA-08 (RF-05) — Dado que o último workspace foi apagado do disco, quando o usuário o escolhe na tela inicial, então o app mostra que a pasta não foi encontrada e continua oferecendo abrir outra pasta.
- CA-09 (RF-06) — Dado o workspace "A" aberto, quando o usuário abre o workspace "B", então todas as telas passam a mostrar os dados de "B" e nada de "A".
- CA-10 (RN-01, RN-02) — Dado um workspace criado à mão, com a estrutura esperada e páginas válidas, quando é aberto, então o app o aceita sem pedir para criar nada.

## Fora do escopo
- Vários workspaces abertos ao mesmo tempo.
- Lista com vários workspaces recentes (só o último aparece).
- Workspace em pasta compartilhada ou de equipe (AD-008).

## Pendências
Nenhuma.
