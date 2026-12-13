# Teia — Projeto

## Visão

App de desktop, de uso pessoal, que gere projetos como partes interligadas, com base de dados, Kanban por parte, uma teia de ligações e uma biblioteca de arquivos, guardando tudo como arquivos Markdown numa pasta comum (`README.md:3`, `docs/ESPECIFICACAO.md:7`).

## Problema

O responsável usa hoje principalmente o **Notion** e o **Obsidian** (AD-018). Cada um cobre só uma parte do que ele precisa:

| Ferramenta | O que o Teia aproveita | O que falta nela |
|---|---|---|
| Notion | base de dados e Kanban "Por status" (`docs/ESPECIFICACAO.md:38-39`) | os dados ficam num serviço online, não em arquivos próprios |
| Obsidian | arquivos Markdown locais, frontmatter, graph view (`docs/ESPECIFICACAO.md:40`, `:46`) | base de dados e Kanban integrados ao modelo de partes |

O Teia junta as duas coisas numa ferramenta local, organizada em partes com Kanban próprio.

## Público e perfis de usuário

| Perfil | O que pode fazer | Fonte |
|---|---|---|
| Usuário único (dono do workspace) | tudo: criar, editar, organizar e sincronizar | `docs/ESPECIFICACAO.md:7` |

Equipe e pasta compartilhada ficam para outro momento (`docs/ESPECIFICACAO.md:9`). Não há login nem permissões.

## Objetivos

1. Substituir o Notion e o Obsidian na gestão pessoal de projetos (AD-018).
2. Os arquivos no disco são a fonte da verdade e continuam editáveis fora do app (AD-002).
3. O app cria, nomeia e organiza os arquivos sozinho (`docs/ESPECIFICACAO.md:7`).
4. Desempenho com até 5.000 páginas: abrir o workspace em até 3 s e refletir mudança externa em até 2 s (AD-021).
5. Cada etapa de construção termina com algo utilizável (`docs/ROADMAP.md:3`).

## Escopo

Marcos em [ROADMAP.md](ROADMAP.md). O M1 vai das etapas 1 a 3 (AD-009).

- Abrir uma pasta como workspace e ler suas páginas.
- Criar projetos (bases de dados) e páginas; editor em blocos que salva em Markdown; painel de propriedades.
- Base de dados na página primária.
- Partes e tarefas, com Kanban por parte e profundidade ilimitada.
- Teia com todos os projetos.
- Pasta de arquivos por parte, nomenclatura automática, importação de arquivos.
- Sincronização das páginas com git e da mídia por uma pasta do drive (AD-031).

## Fora do escopo

- Uso em equipe e pasta compartilhada (`docs/ESPECIFICACAO.md:9`).
- Objetivos dentro do app, por ora (`docs/ESPECIFICACAO.md:10`). [PENDENTE: Q-023]
- Uso em mais de um computador (`docs/ESPECIFICACAO.md:7`).
- macOS e Linux (AD-020).

## Restrições

- **Técnicas:** desktop com Tauri 2 + React + TypeScript, já em uso (AD-001); só Windows (AD-020).
- **Flexibilidade:** as decisões podem mudar durante os testes; as regras-chave (nomes de arquivo, título, valores de propriedades, conflitos, criação de páginas) precisam ser alteráveis sem reescrever o app (AD-032).
- **Formato:** páginas em Markdown com frontmatter, legíveis por outras ferramentas (AD-003).
- **Legais (LGPD):** os dados ficam no computador do usuário e nos serviços dele próprio (git privado, drive) (`docs/ESPECIFICACAO.md:87-91`). Não foi identificado tratamento de dados de terceiros.
- **Prazo e orçamento:** [PENDENTE: Q-029]

## Partes interessadas

| Quem | Papel | Origem |
|---|---|---|
| Dono da conta `henrodrigues` no GitHub | Responsável: decide e valida as entregas | AD-019 |
| Alexandre | Autor do código e da especificação iniciais (`src-tauri/Cargo.toml:5`, commit `8381581`) | histórico |

## Fonte da especificação

A pasta `.specs/` é a fonte oficial (AD-017). `docs/ESPECIFICACAO.md` passa a ser histórico; o documento vivo que ela cita (`docs/ESPECIFICACAO.md:3`) não é mais referência.
