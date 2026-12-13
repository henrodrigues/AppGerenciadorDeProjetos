# Testes

## O que existe

Apenas testes de unidade em Rust, no módulo `testes` de `src-tauri/src/workspace.rs:173-239`:

| Teste | O que verifica |
|---|---|
| `separa_cabecalho_e_corpo` | separa frontmatter e corpo |
| `sem_cabecalho` | arquivo sem `---` ou sem fechamento |
| `interpreta_tarefa_completa` | todos os campos do exemplo; título vem do nome do arquivo, não do `#` do texto (AD-025) |
| `primaria_sem_projeto_usa_nome_da_pasta` | primária sem `projeto` (AD-024), título = nome da pasta (AD-033), quebra de linha CRLF |
| `erros_viram_mensagem` | sem cabeçalho, `tipo` inválido, parte sem `projeto` |
| `le_workspace` | percorre pastas, ignora ocultos e não-`.md`, gera aviso |

No commit `8381581` havia 3 testes; os 6 acima estão na pasta de trabalho, ainda sem commit.

## Como rodar

```
cd src-tauri && cargo test
```

(`README.md:36-38`). O CI roda o mesmo comando a cada push em `main` e em pull requests (`.github/workflows/ci.yml:3-6`, `:23-25`), depois de `npm run build`, que faz a checagem de tipos do TypeScript (`package.json:8`).

## Situação atual

- `npm run build` passou em 2026-12-12 com as mudanças da Etapa 1.
- **`cargo test` ainda não rodou sobre essas mudanças**: a máquina de desenvolvimento não tem Rust instalado (`cargo: command not found`). A primeira verificação será o CI depois do push.

## Sem cobertura

- Interface (React): nenhum teste nem ferramenta de teste instalada (`package.json:19-26`).
- Comando `ler_workspace` em `src-tauri/src/lib.rs:5-9` (só a função interna é testada).
- Ponta a ponta (abrir pasta pelo diálogo, exibir contagem).
- Pastas sem permissão de leitura dentro de `projetos/` (ver CONCERNS.md).
