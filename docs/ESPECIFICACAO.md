# Especificação — Teia

> **Histórico.** A especificação oficial agora fica em [`.specs/`](../.specs/) (decisão AD-017, 2026-12-12). Este arquivo é mantido como registro da versão original e não é mais atualizado.

Cópia em Markdown da especificação. A versão viva fica no [documento no Claude](https://claude.ai/artifact/Ctg1P13XagcxBKCAGsb8FY).

## Visão geral

App de desktop para uso pessoal, num computador só, que gere projetos como partes interligadas. Abre uma pasta como workspace, igual ao VS Code, e cria, nomeia e organiza os arquivos sozinho.

- Equipe e pasta compartilhada ficam para outro momento.
- Objetivos ficam de fora por ora.
- Os arquivos no disco são a fonte da verdade.

## Modelo de projeto

Todo projeto nasce de uma página primária; cada linha da base de dados é uma página. Um campo da própria página define se ela é **parte** ou **tarefa**.

```
Página primária (centro, sem Kanban, gerida pela base de dados)
├── Tarefa isolada (linha da base de dados)
└── Parte secundária (nó na teia + Kanban próprio)
    ├── Tarefa (cartão do Kanban)
    └── Parte terciária (criada no Kanban da secundária, com Kanban próprio)
        └── … sem limite de profundidade
```

1. A página primária fica no centro da teia; tem base de dados e não tem Kanban.
2. Página marcada como parte vira parte secundária: ganha nó na teia e o primeiro Kanban.
3. Parte terciária só nasce dentro do Kanban de uma parte secundária; idem para os níveis seguintes.
4. Toda parte tem seu Kanban, com colunas personalizadas.
5. Tarefa pode virar parte a qualquer momento; parte continua parte até ser excluída.
6. Cada nó da teia liga só no nó de onde nasceu.
7. Página em duas partes ou dois projetos: permitido, regra a definir.

## Visualizações

| Visualização | Onde | Para quê | Referência |
| --- | --- | --- | --- |
| Base de dados | Página primária | Partes e tarefas isoladas do projeto | Tabela do Notion |
| Kanban | Cada parte (menos a primária) | Lista de tarefas da parte | Visualização "Por status" do Notion |
| Teia | Uma vista com todos os projetos | Partes e ligações | Graph view do Obsidian |

Base de dados e Kanban leem a mesma tabela de páginas.

## Formato das páginas

Markdown com frontmatter, como no Obsidian. Kanban, base de dados e teia são calculados a partir das propriedades.

```yaml
---
id: 01JF8K2...        # fixo, não muda se o arquivo for renomeado
tipo: tarefa          # primaria | parte | tarefa
pai: 01JF7Z9...       # página de onde nasceu
projeto: 01JF7A1...
coluna: Em andamento  # coluna no Kanban da parte pai
status: Em andamento
prazo: 2026-12-15
prioridade: Alta
criado: 2026-12-01
tags: [roteiro]
---
# Revisar roteiro
```

Partes guardam também `colunas: [...]` com as colunas do seu Kanban. Editor em blocos estilo Notion salvando em Markdown.

## Workspace e arquivos

```
MeuWorkspace/
├── .app/                  configurações + índice (índice fora do git)
├── projetos/
│   └── nome-do-projeto/
│       ├── _projeto.md    página primária
│       ├── partes/
│       └── tarefas/
└── arquivos/
    └── nome-do-projeto/
        └── nome-da-parte/ criada quando a página vira parte
```

- Arquivo de tarefa recebe o nome *parte atual + nome da tarefa*.
- Vigia de arquivos detecta mudanças externas e atualiza tudo.
- Arquivos existentes podem ser importados (copiados e renomeados).

## Sincronização

| O quê | Para onde | Como |
| --- | --- | --- |
| `projetos/` e configurações | Repositório git privado | Commit e envio automáticos após alguns minutos sem edição |
| `arquivos/` (mídia) | Drive na nuvem | Fora do git; serviço a definir |
| Índice | Nenhum lugar | Reconstruído ao abrir |

## Tecnologia

| Camada | Escolha |
| --- | --- |
| Base | Tauri 2 (Rust), WebView2 |
| Interface | React + TypeScript |
| Editor | TipTap ou BlockNote, salvando em Markdown |
| Kanban | dnd-kit |
| Teia | sigma.js (WebGL) |
| Índice | SQLite |
| Vigia | crate `notify` |
| Versionamento | `git2` |
