//! Leitura do workspace: encontra as páginas (.md) dentro de `projetos/` e
//! interpreta o cabeçalho (frontmatter YAML) de cada uma no modelo `Pagina`.
//! Etapa 1 da especificação. O índice SQLite e o vigia de arquivos entram depois.

use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::Path;
use std::time::SystemTime;
use walkdir::WalkDir;

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum TipoPagina {
    Primaria,
    Parte,
    Tarefa,
}

/// Campos do frontmatter, como estão no arquivo. Campos desconhecidos são ignorados.
#[derive(Debug, Deserialize)]
struct Cabecalho {
    id: String,
    tipo: TipoPagina,
    pai: Option<String>,
    projeto: Option<String>,
    coluna: Option<String>,
    status: Option<String>,
    prazo: Option<String>,
    prioridade: Option<String>,
    criado: Option<String>,
    #[serde(default)]
    tags: Vec<String>,
    colunas: Option<Vec<String>>,
}

/// Página pronta para a interface. Espelha `Pagina` em `src/types.ts`.
#[derive(Debug, Serialize, PartialEq)]
pub struct Pagina {
    pub id: String,
    pub titulo: String,
    pub tipo: TipoPagina,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pai: Option<String>,
    pub projeto: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub coluna: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub prazo: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub prioridade: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub criado: Option<String>,
    pub tags: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub colunas: Option<Vec<String>>,
    /// Caminho relativo à raiz do workspace, sempre com `/`.
    pub caminho: String,
}

/// Gravidade de um aviso: `problema` (o arquivo ficou de fora ou precisa de atenção)
/// ou `corrigido` (o app consertou sozinho e só está informando).
#[derive(Debug, Clone, Copy, Serialize, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum TipoAviso {
    Problema,
    Corrigido,
}

/// Arquivo ou pasta que exigiu atenção durante a leitura, e o motivo.
#[derive(Debug, Serialize, PartialEq)]
pub struct Aviso {
    pub caminho: String,
    pub mensagem: String,
    pub tipo: TipoAviso,
}

#[derive(Debug, Serialize, PartialEq, Default)]
pub struct Workspace {
    pub paginas: Vec<Pagina>,
    pub avisos: Vec<Aviso>,
}

/// Pastas que formam a estrutura de um workspace (AD-006).
pub const PASTAS_DO_WORKSPACE: [&str; 3] = ["projetos", "arquivos", ".app"];

/// Situação de uma pasta escolhida para abrir como workspace.
#[derive(Debug, Clone, Copy, Serialize, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum EstadoPasta {
    /// Já tem `projetos/`: pode ser lida.
    Workspace,
    /// Existe, mas não tem `projetos/`: o app pergunta se pode preparar (AD-012).
    SemEstrutura,
}

/// Diz se a pasta já é um workspace. Erro se a pasta não existe (RF-05).
pub fn verificar_pasta(raiz: &Path) -> Result<EstadoPasta, String> {
    if !raiz.is_dir() {
        return Err(format!("Pasta não encontrada: {}", raiz.display()));
    }
    Ok(if raiz.join("projetos").is_dir() { EstadoPasta::Workspace } else { EstadoPasta::SemEstrutura })
}

/// Cria as pastas que faltam da estrutura do workspace. Não mexe no que já existe (AD-012).
pub fn preparar_workspace(raiz: &Path) -> Result<(), String> {
    if !raiz.is_dir() {
        return Err(format!("Pasta não encontrada: {}", raiz.display()));
    }
    for pasta in PASTAS_DO_WORKSPACE {
        std::fs::create_dir_all(raiz.join(pasta))
            .map_err(|e| format!("não foi possível criar a pasta {pasta}: {e}"))?;
    }
    Ok(())
}

/// Lê todas as páginas `.md` em `<raiz>/projetos`, ignorando pastas e arquivos ocultos.
/// Arquivo ou pasta com problema vira aviso e não impede a leitura dos demais (RF-05).
/// IDs repetidos são corrigidos no disco (AD-023).
pub fn ler_workspace(raiz: &Path) -> Result<Workspace, String> {
    ler_workspace_com(raiz, data_de_criacao)
}

/// Igual a `ler_workspace`, mas recebe a função que diz quando cada arquivo foi criado
/// (permite testar a escolha da cópia mais recente).
pub fn ler_workspace_com(
    raiz: &Path,
    data_de: impl Fn(&Path) -> Option<SystemTime>,
) -> Result<Workspace, String> {
    let projetos = raiz.join("projetos");
    if !projetos.is_dir() {
        return Err(format!("Pasta não encontrada: {}", projetos.display()));
    }
    let mut ws = Workspace::default();
    let entradas = WalkDir::new(&projetos)
        .into_iter()
        .filter_entry(|e| !e.file_name().to_string_lossy().starts_with('.'));
    for entrada in entradas {
        let entrada = match entrada {
            Ok(e) => e,
            Err(erro) => {
                // C-07: uma pasta ilegível não derruba a leitura inteira.
                let caminho = erro.path().map(|p| relativo(raiz, p)).unwrap_or_default();
                ws.avisos.push(Aviso {
                    caminho,
                    mensagem: format!("não foi possível ler a pasta: {erro}"),
                    tipo: TipoAviso::Problema,
                });
                continue;
            }
        };
        let caminho = entrada.path();
        if !entrada.file_type().is_file() || caminho.extension().and_then(|x| x.to_str()) != Some("md") {
            continue;
        }
        let rel = relativo(raiz, caminho);
        let resultado = std::fs::read_to_string(caminho)
            .map_err(|e| format!("não foi possível ler: {e}"))
            .and_then(|texto| interpretar_pagina(&rel, &texto));
        match resultado {
            Ok(pagina) => ws.paginas.push(pagina),
            Err(mensagem) => ws.avisos.push(Aviso { caminho: rel, mensagem, tipo: TipoAviso::Problema }),
        }
    }
    resolver_ids_repetidos(raiz, &mut ws, data_de);
    ws.paginas.sort_by(|a, b| a.caminho.cmp(&b.caminho));
    ws.avisos.sort_by(|a, b| a.caminho.cmp(&b.caminho));
    Ok(ws)
}

fn relativo(raiz: &Path, caminho: &Path) -> String {
    caminho.strip_prefix(raiz).unwrap_or(caminho).to_string_lossy().replace('\\', "/")
}

/// Data usada para saber qual cópia é a mais recente. No Windows, copiar um arquivo
/// preserva a data de modificação, mas não a de criação; por isso a criação vem primeiro.
fn data_de_criacao(caminho: &Path) -> Option<SystemTime> {
    let meta = std::fs::metadata(caminho).ok()?;
    meta.created().or_else(|_| meta.modified()).ok()
}

/// Regra de IDs repetidos (AD-023): a página mais antiga mantém o `id`; cada cópia mais
/// recente recebe um `id` novo, gravado no arquivo, e gera um aviso. Se não for possível
/// gravar, a cópia fica de fora e o aviso vira problema.
/// Regra isolada aqui de propósito: as decisões podem mudar nos testes (AD-032).
fn resolver_ids_repetidos(
    raiz: &Path,
    ws: &mut Workspace,
    data_de: impl Fn(&Path) -> Option<SystemTime>,
) {
    let mut grupos: HashMap<String, Vec<usize>> = HashMap::new();
    for (i, p) in ws.paginas.iter().enumerate() {
        grupos.entry(p.id.clone()).or_default().push(i);
    }
    let mut repetidos: Vec<Vec<usize>> = grupos.into_values().filter(|v| v.len() > 1).collect();
    repetidos.sort(); // ordem estável dos avisos
    let mut fora = Vec::new();
    for mut grupo in repetidos {
        grupo.sort_by(|&a, &b| {
            let (pa, pb) = (&ws.paginas[a], &ws.paginas[b]);
            data_de(&raiz.join(&pa.caminho))
                .cmp(&data_de(&raiz.join(&pb.caminho)))
                .then_with(|| pa.caminho.cmp(&pb.caminho))
        });
        let original = ws.paginas[grupo[0]].caminho.clone();
        for &i in &grupo[1..] {
            let novo = ulid::Ulid::new().to_string();
            let caminho = ws.paginas[i].caminho.clone();
            match gravar_novo_id(&raiz.join(&caminho), &novo) {
                Ok(()) => {
                    let pagina = &mut ws.paginas[i];
                    let antigo = std::mem::replace(&mut pagina.id, novo.clone());
                    if pagina.tipo == TipoPagina::Primaria && pagina.projeto == antigo {
                        pagina.projeto = novo.clone();
                    }
                    ws.avisos.push(Aviso {
                        caminho,
                        mensagem: format!("id {antigo} repetido em {original}; recebeu o id novo {novo}"),
                        tipo: TipoAviso::Corrigido,
                    });
                }
                Err(erro) => {
                    fora.push(i);
                    ws.avisos.push(Aviso {
                        caminho,
                        mensagem: format!("id repetido em {original}; não foi possível gravar um id novo: {erro}"),
                        tipo: TipoAviso::Problema,
                    });
                }
            }
        }
    }
    fora.sort_unstable();
    for i in fora.into_iter().rev() {
        ws.paginas.remove(i);
    }
}

fn gravar_novo_id(caminho: &Path, novo: &str) -> Result<(), String> {
    let texto = std::fs::read_to_string(caminho).map_err(|e| e.to_string())?;
    let novo_texto = trocar_id(&texto, novo).ok_or("linha `id:` não encontrada no cabeçalho")?;
    std::fs::write(caminho, novo_texto).map_err(|e| e.to_string())
}

/// Troca só o valor de `id:` no cabeçalho. Todo o resto do arquivo fica byte a byte igual
/// (BOM, quebras de linha, comentário na mesma linha, demais campos e corpo) — AD-013.
pub fn trocar_id(texto: &str, novo: &str) -> Option<String> {
    let (bom, corpo) = match texto.strip_prefix('\u{feff}') {
        Some(resto) => ("\u{feff}", resto),
        None => ("", texto),
    };
    let mut pos = 0;
    for (n, linha) in corpo.split_inclusive('\n').enumerate() {
        let conteudo = linha.trim_end_matches(['\r', '\n']);
        if n == 0 {
            if conteudo.trim_end() != "---" {
                return None;
            }
        } else if conteudo.trim_end() == "---" {
            return None;
        } else if let Some(valor) = conteudo.strip_prefix("id:") {
            let comentario = valor.find(" #").map(|k| &valor[k..]).unwrap_or("");
            let fim_de_linha = &linha[conteudo.len()..];
            return Some(format!(
                "{bom}{}id: {novo}{comentario}{fim_de_linha}{}",
                &corpo[..pos],
                &corpo[pos + linha.len()..]
            ));
        }
        pos += linha.len();
    }
    None
}

/// Monta a `Pagina` a partir do texto do arquivo.
/// Página primária sem `projeto` é o próprio projeto (usa o seu `id`) — AD-024.
pub fn interpretar_pagina(caminho: &str, texto: &str) -> Result<Pagina, String> {
    let (cabecalho, _corpo) = separar(texto);
    let cabecalho = cabecalho.ok_or("sem cabeçalho (frontmatter)")?;
    let c: Cabecalho =
        serde_yaml::from_str(cabecalho).map_err(|e| format!("cabeçalho inválido: {e}"))?;
    let projeto = match (c.projeto, c.tipo) {
        (Some(p), _) => p,
        (None, TipoPagina::Primaria) => c.id.clone(),
        (None, _) => return Err("falta o campo `projeto`".into()),
    };
    let titulo = titulo_da_pagina(caminho, c.tipo);
    Ok(Pagina {
        id: c.id,
        titulo,
        tipo: c.tipo,
        pai: c.pai,
        projeto,
        coluna: c.coluna,
        status: c.status,
        prazo: c.prazo,
        prioridade: c.prioridade,
        criado: c.criado,
        tags: c.tags,
        colunas: c.colunas,
        caminho: caminho.to_string(),
    })
}

/// Separa o cabeçalho (entre o `---` da 1ª linha e o `---` seguinte) do corpo.
/// Sem cabeçalho fechado, devolve `None` e o texto inteiro como corpo.
pub fn separar(texto: &str) -> (Option<&str>, &str) {
    let texto = texto.strip_prefix('\u{feff}').unwrap_or(texto);
    let mut linhas = texto.split_inclusive('\n');
    match linhas.next() {
        Some(primeira) if primeira.trim_end() == "---" => {
            let inicio = primeira.len();
            let mut pos = inicio;
            for linha in linhas {
                if linha.trim_end() == "---" {
                    let cabecalho = texto[inicio..pos].trim_end_matches(['\r', '\n']);
                    return (Some(cabecalho), &texto[pos + linha.len()..]);
                }
                pos += linha.len();
            }
            (None, texto)
        }
        _ => (None, texto),
    }
}

/// Regra do título (AD-025, AD-033): o título é o nome do arquivo, sem extensão.
/// A página primária (sempre `_projeto.md`) usa o nome da pasta do projeto.
/// Regra isolada aqui de propósito: as decisões podem mudar nos testes (AD-032).
pub fn titulo_da_pagina(caminho: &str, tipo: TipoPagina) -> String {
    let p = Path::new(caminho);
    let pasta = p.parent().and_then(|d| d.file_name()).and_then(|s| s.to_str());
    match (tipo, pasta) {
        (TipoPagina::Primaria, Some(pasta)) => pasta.to_string(),
        _ => p.file_stem().and_then(|s| s.to_str()).unwrap_or(caminho).to_string(),
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn separa_cabecalho_e_corpo() {
        let t = "---\nid: 01ABC\ntipo: parte\n---\n# Montagem\n";
        assert_eq!(separar(t), (Some("id: 01ABC\ntipo: parte"), "# Montagem\n"));
    }

    #[test]
    fn sem_cabecalho() {
        assert_eq!(separar("# Só texto\n"), (None, "# Só texto\n"));
        assert_eq!(separar("---\nid: aberto").0, None);
    }

    #[test]
    fn interpreta_tarefa_completa() {
        let t = "---\nid: 01T\ntipo: tarefa\npai: 01P\nprojeto: 01A\ncoluna: Em andamento\n\
                 prazo: 2026-12-15\nprioridade: Alta\ncriado: 2026-12-01\ntags: [roteiro]\nextra: 1\n---\n\
                 \n# Outro título no texto\n";
        let p = interpretar_pagina("projetos/v/tarefas/Revisar roteiro.md", t).unwrap();
        assert_eq!(p.id, "01T");
        assert_eq!(p.titulo, "Revisar roteiro");
        assert_eq!(p.tipo, TipoPagina::Tarefa);
        assert_eq!(p.pai.as_deref(), Some("01P"));
        assert_eq!(p.projeto, "01A");
        assert_eq!(p.prazo.as_deref(), Some("2026-12-15"));
        assert_eq!(p.tags, vec!["roteiro".to_string()]);
        assert_eq!(p.colunas, None);
    }

    #[test]
    fn primaria_sem_projeto_usa_nome_da_pasta() {
        let p = interpretar_pagina("projetos/Vídeo institucional/_projeto.md", "---\r\nid: 01A\r\ntipo: primaria\r\n---\r\n# X\r\n").unwrap();
        assert_eq!(p.projeto, "01A");
        assert_eq!(p.titulo, "Vídeo institucional");
        assert!(p.tags.is_empty());
    }

    #[test]
    fn erros_viram_mensagem() {
        assert!(interpretar_pagina("a.md", "# sem cabeçalho").is_err());
        assert!(interpretar_pagina("a.md", "---\nid: 1X\ntipo: outro\n---\n").is_err());
        assert!(interpretar_pagina("a.md", "---\nid: 1X\ntipo: parte\n---\n").is_err());
    }

    #[test]
    fn le_workspace() {
        let raiz = std::env::temp_dir().join(format!("teia-teste-ws-{}", std::process::id()));
        let pasta = raiz.join("projetos/video/partes");
        std::fs::create_dir_all(&pasta).unwrap();
        std::fs::create_dir_all(raiz.join("projetos/.oculta")).unwrap();
        std::fs::write(raiz.join("projetos/video/_projeto.md"), "---\nid: 01A\ntipo: primaria\n---\n# Vídeo\n").unwrap();
        std::fs::write(pasta.join("montagem.md"), "# sem cabeçalho").unwrap();
        std::fs::write(pasta.join("foto.jpg"), "x").unwrap();
        std::fs::write(raiz.join("projetos/.oculta/x.md"), "x").unwrap();

        let ws = ler_workspace(&raiz).unwrap();
        std::fs::remove_dir_all(&raiz).unwrap();

        assert_eq!(ws.paginas.len(), 1);
        assert_eq!(ws.paginas[0].caminho, "projetos/video/_projeto.md");
        assert_eq!(ws.paginas[0].titulo, "video");
        assert_eq!(ws.avisos.len(), 1);
        assert_eq!(ws.avisos[0].caminho, "projetos/video/partes/montagem.md");
    }

    fn pasta_temporaria(nome: &str) -> std::path::PathBuf {
        let raiz = std::env::temp_dir().join(format!("teia-teste-{nome}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&raiz);
        raiz
    }

    #[test]
    fn verifica_a_situacao_da_pasta() {
        let raiz = pasta_temporaria("verificar");
        assert!(verificar_pasta(&raiz).is_err());
        std::fs::create_dir_all(&raiz).unwrap();
        assert_eq!(verificar_pasta(&raiz), Ok(EstadoPasta::SemEstrutura));
        std::fs::create_dir_all(raiz.join("projetos")).unwrap();
        assert_eq!(verificar_pasta(&raiz), Ok(EstadoPasta::Workspace));
        std::fs::remove_dir_all(&raiz).unwrap();
    }

    #[test]
    fn prepara_pasta_vazia_e_abre_com_zero_paginas() {
        let raiz = pasta_temporaria("preparar");
        std::fs::create_dir_all(&raiz).unwrap();
        preparar_workspace(&raiz).unwrap();
        for pasta in PASTAS_DO_WORKSPACE {
            assert!(raiz.join(pasta).is_dir(), "faltou {pasta}");
        }
        let ws = ler_workspace(&raiz).unwrap();
        assert!(ws.paginas.is_empty() && ws.avisos.is_empty());
        std::fs::remove_dir_all(&raiz).unwrap();
    }

    #[test]
    fn preparar_nao_mexe_no_que_ja_existe() {
        let raiz = pasta_temporaria("preparar-existente");
        std::fs::create_dir_all(raiz.join("arquivos")).unwrap();
        std::fs::write(raiz.join("arquivos/foto.txt"), "x").unwrap();
        std::fs::write(raiz.join("notas.md"), "minhas notas").unwrap();
        preparar_workspace(&raiz).unwrap();
        preparar_workspace(&raiz).unwrap();
        assert_eq!(std::fs::read_to_string(raiz.join("arquivos/foto.txt")).unwrap(), "x");
        assert_eq!(std::fs::read_to_string(raiz.join("notas.md")).unwrap(), "minhas notas");
        assert_eq!(verificar_pasta(&raiz), Ok(EstadoPasta::Workspace));
        std::fs::remove_dir_all(&raiz).unwrap();
    }

    #[test]
    fn preparar_pasta_inexistente_da_erro() {
        let raiz = pasta_temporaria("preparar-inexistente");
        assert!(preparar_workspace(&raiz).is_err());
        assert!(!raiz.exists());
    }

    fn em_segundos(s: u64) -> Option<SystemTime> {
        Some(SystemTime::UNIX_EPOCH + std::time::Duration::from_secs(s))
    }

    #[test]
    fn troca_so_o_id() {
        let t = "\u{feff}---\r\nid: 01VELHO # fixo\r\ntipo: tarefa\r\n---\r\n# Corpo\r\nid: não mexer\r\n";
        assert_eq!(
            trocar_id(t, "01NOVO").as_deref(),
            Some("\u{feff}---\r\nid: 01NOVO # fixo\r\ntipo: tarefa\r\n---\r\n# Corpo\r\nid: não mexer\r\n")
        );
        assert_eq!(trocar_id("# sem cabeçalho\n", "X"), None);
        assert_eq!(trocar_id("---\ntipo: parte\n---\nid: no corpo\n", "X"), None);
    }

    #[test]
    fn id_repetido_recebe_id_novo_na_copia_mais_recente() {
        let raiz = pasta_temporaria("ids");
        let pasta = raiz.join("projetos/video/tarefas");
        std::fs::create_dir_all(&pasta).unwrap();
        let texto = "---\nid: 01REPETIDO\ntipo: tarefa\nprojeto: 01P\n---\nTexto.\n";
        std::fs::write(pasta.join("original.md"), texto).unwrap();
        std::fs::write(pasta.join("copia.md"), texto).unwrap();

        let ws = ler_workspace_com(&raiz, |p| em_segundos(if p.ends_with("copia.md") { 2 } else { 1 })).unwrap();
        let texto_original = std::fs::read_to_string(pasta.join("original.md")).unwrap();
        let texto_copia = std::fs::read_to_string(pasta.join("copia.md")).unwrap();
        std::fs::remove_dir_all(&raiz).unwrap();

        assert_eq!(ws.paginas.len(), 2);
        let original = ws.paginas.iter().find(|p| p.caminho.ends_with("original.md")).unwrap();
        let copia = ws.paginas.iter().find(|p| p.caminho.ends_with("copia.md")).unwrap();
        assert_eq!(original.id, "01REPETIDO");
        assert_ne!(copia.id, "01REPETIDO");
        assert_eq!(texto_original, texto);
        assert_eq!(texto_copia, texto.replace("01REPETIDO", &copia.id));
        assert_eq!(ws.avisos.len(), 1);
        assert_eq!(ws.avisos[0].tipo, TipoAviso::Corrigido);
        assert!(ws.avisos[0].caminho.ends_with("copia.md"));
    }

    #[test]
    fn primaria_copiada_vira_projeto_novo() {
        let raiz = pasta_temporaria("primaria");
        for p in ["projetos/A", "projetos/B"] {
            std::fs::create_dir_all(raiz.join(p)).unwrap();
            std::fs::write(raiz.join(p).join("_projeto.md"), "---\nid: 01PRIM\ntipo: primaria\n---\n").unwrap();
        }
        let ws = ler_workspace_com(&raiz, |p| em_segundos(if p.starts_with(raiz.join("projetos/B")) { 2 } else { 1 })).unwrap();
        std::fs::remove_dir_all(&raiz).unwrap();

        let b = ws.paginas.iter().find(|p| p.titulo == "B").unwrap();
        assert_ne!(b.id, "01PRIM");
        assert_eq!(b.projeto, b.id);
        assert_eq!(ws.paginas.iter().find(|p| p.titulo == "A").unwrap().id, "01PRIM");
    }

    /// C-07: no Windows, nega a listagem de uma pasta e confere que o resto é lido.
    #[cfg(windows)]
    #[test]
    fn pasta_sem_permissao_vira_aviso() {
        use std::process::Command;
        let raiz = pasta_temporaria("permissao");
        let bloqueada = raiz.join("projetos").join("bloqueado");
        std::fs::create_dir_all(&bloqueada).unwrap();
        std::fs::write(raiz.join("projetos").join("ok.md"), "---\nid: 01A\ntipo: primaria\n---\n").unwrap();
        std::fs::write(bloqueada.join("x.md"), "---\nid: 01B\ntipo: primaria\n---\n").unwrap();
        // *S-1-1-0 = "Todos", independente do idioma do Windows.
        let negar = Command::new("icacls").arg(&bloqueada).args(["/deny", "*S-1-1-0:(RD)"]).status();
        if !matches!(negar, Ok(s) if s.success()) {
            std::fs::remove_dir_all(&raiz).unwrap();
            return; // ambiente sem icacls: nada a testar
        }
        let ws = ler_workspace(&raiz);
        let _ = Command::new("icacls").arg(&bloqueada).args(["/remove:d", "*S-1-1-0"]).status();
        std::fs::remove_dir_all(&raiz).unwrap();

        let ws = ws.unwrap();
        assert_eq!(ws.paginas.len(), 1);
        assert!(ws.avisos.iter().any(|a| a.tipo == TipoAviso::Problema && a.caminho.ends_with("bloqueado")));
    }
}
