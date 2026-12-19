# Riscos, dívidas e inconsistências

| # | Achado | Fonte | Risco | Decisão / pergunta |
|---|---|---|---|---|
| C-01 | Mudanças da Etapa 1 (diálogo de pasta, leitura do frontmatter) estão só na pasta de trabalho, sem commit | `git status` | Perda de trabalho; CI ainda não validou | ✅ resolvido pelo PR #6 |
| C-02 | Código Rust novo nunca foi compilado: não há Rust na máquina de desenvolvimento | `TESTING.md` | Erro de compilação só aparece no CI | ✅ CI de 13/12/2026 compilou sem erros nem avisos; 6 de 6 testes |
| C-03 | A "versão viva" da especificação e o canvas de telas estão em outra conta, inacessíveis | `README.md:5-6`, `docs/ESPECIFICACAO.md:3` | `docs/ESPECIFICACAO.md` pode estar desatualizada | ✅ AD-017: README aponta para `.specs/`; `docs/` marcado como histórico |
| C-04 | Autoria e identificador do app apontam para o dono anterior: `authors = ["Alexandre"]`, `identifier: br.alexandre.teia` | `src-tauri/Cargo.toml:5`, `src-tauri/tauri.conf.json:5` | Trocar o identificador depois muda onde o Windows guarda os dados do app (perde o último workspace lembrado) | ✅ AD-019: `authors = ["henrodrigues"]`, `identifier: io.github.henrodrigues.teia` |
| C-05 | Linha solta `# AppGerenciadorDeProjetos` no fim do README, vinda de um commit local "first commit" | `README.md` | Cosmético | ✅ removida; o commit foi desfeito antes do primeiro push (13/12/2026) |
| C-06 | `csp: null` desativa a política de segurança de conteúdo da janela | `src-tauri/tauri.conf.json:22-24` | Quando o editor exibir Markdown de arquivos externos, conteúdo malicioso pode executar script | — |
| C-07 | Um único erro ao percorrer pastas (por exemplo, pasta sem permissão) aborta a leitura inteira, enquanto erros por arquivo viram aviso | `src-tauri/src/workspace.rs:85` vs `:98-101` | Workspace inteiro deixa de abrir por causa de uma pasta | AD-022; resolvido na fase 2 (PR #7) |
| C-08 | Modelo `Pagina` duplicado à mão em Rust e TypeScript | `src-tauri/src/workspace.rs:36-58`, `src/types.ts:6-25` | Divergência silenciosa entre as duas pontas | — |
| C-09 | `serde_yaml` 0.9 não recebe mais manutenção | `src-tauri/Cargo.toml:27` | Sem correções futuras; trocar por um fork mantido | — |
| C-10 | Valores numéricos sem aspas em campos de texto (ex.: `prioridade: 1`) fazem a página inteira virar aviso | `src-tauri/src/workspace.rs:19-32` | Páginas válidas para o usuário rejeitadas | AD-010; Q-036 |
| C-11 | Regras de leitura implementadas sem decisão do responsável: primária sem `projeto` usa o próprio `id`; IDs duplicados não são detectados | `src-tauri/src/workspace.rs:115-119` | Comportamento pode contrariar a intenção | ✅ AD-024 confirma a primária; IDs duplicados em C-15 |
| C-12 | Telas descrevem bibliotecas e etapas em texto fixo, sem dados | `src/views/*.tsx` | Nenhum (placeholder conhecido) | — |
| C-13 | Sem lint/formatador configurado | `git ls-files` | Estilo diverge com mais contribuidores | — |
| C-14 | O app lê o texto inteiro de todas as páginas a cada abertura | `src-tauri/src/workspace.rs:95-97` | Lento em workspaces grandes até existir o índice | AD-021: até 5.000 páginas em 3 s |
| C-15 | O código da Etapa 1 ainda não cobre: IDs duplicados (AD-023), conversão de arquivos (AD-022, AD-038), pasta sem permissão como aviso (C-07), criação da estrutura do workspace (AD-012), listas de valores (AD-010, AD-039). Já alinhados: tela inicial (AD-027), título (AD-025, AD-033), IDs duplicados e pasta sem permissão (PR #7), criação da estrutura do workspace (PR #8) | `src-tauri/src/workspace.rs`, `src/App.tsx` | Comportamento atual incompleto em relação à spec | AD-010, AD-012, AD-022, AD-023, AD-038, AD-039 |
| C-16 | As decisões podem mudar nos testes, mas regras como nome de arquivo, título e tratamento de problemas estão escritas direto no código de leitura | `src-tauri/src/workspace.rs:110-170` | Mudar uma decisão exige mexer em vários pontos | AD-032 |
| C-17 | Mudanças de 2026-12-12 (tela inicial, título, identificador) também estão sem commit e o Rust não foi compilado | `git status` | Igual a C-01 e C-02 | ✅ resolvido pelo PR #6 |
| C-18 | As actions do CI (`checkout`, `setup-node`, `upload-artifact` v4) usam o Node 20, que o GitHub está descontinuando | `.github/workflows/ci.yml:12-28` | O CI pode parar quando o Node 20 for removido dos runners | — |
| C-19 | Ao copiar a pasta de um projeto inteiro, as páginas da cópia ganham `id` novo, mas `pai` e `projeto` continuam apontando para a primária original | `src-tauri/src/workspace.rs` (`resolver_ids_repetidos`) | Linhas da cópia aparecem no projeto original | Q-038 |
