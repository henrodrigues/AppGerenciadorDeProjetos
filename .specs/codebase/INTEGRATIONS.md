# Integrações

## Em uso

| Integração | Para quê | Fonte |
|---|---|---|
| Sistema de arquivos local | ler as páginas `.md` do workspace | `src-tauri/src/workspace.rs:75-106` |
| Diálogo nativo de pastas (plugin Tauri) | escolher o workspace | `src/App.tsx:40-43`, `src-tauri/src/lib.rs:15` |
| `localStorage` da WebView | lembrar o último workspace | `src/App.tsx:20`, `:26`, `:33` |
| GitHub Actions | build, testes e instalador | `.github/workflows/ci.yml` |

Não há APIs externas, webhooks nem filas.

## Planejadas

| Integração | Para quê | Fonte |
|---|---|---|
| Repositório git privado | commit e envio automáticos de `projetos/` e configurações | `docs/ESPECIFICACAO.md:89` |
| Drive na nuvem | sincronizar a mídia de `arquivos/` por uma pasta do próprio cliente do drive; o Teia não integra o serviço | `docs/ESPECIFICACAO.md:90`, AD-031 |

## Variáveis de ambiente

- `TAURI_DEV_HOST` (opcional, só desenvolvimento): host do servidor Vite para dispositivos remotos (`vite.config.ts:5`, `:19-26`).
- Nenhuma outra; não existe `.env.example`.

## Documentos externos citados

O README aponta para dois artefatos no Claude: a "versão viva" da especificação e o canvas de telas (`README.md:5-6`). Eles pertencem a outra conta e não puderam ser lidos. Decidido: `.specs/` é a fonte oficial e esses links deixam de ser referência (AD-017).
