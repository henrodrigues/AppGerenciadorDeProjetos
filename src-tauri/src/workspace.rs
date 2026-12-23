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
    propriedades: Option<Vec<String>>,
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
    /// Só na primária: propriedades que viram colunas da base de dados (AD-043).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub propriedades: Option<Vec<String>>,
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
    /// Só em arquivos sem cabeçalho cuja pasta permite deduzir a página (AD-038).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub conversao: Option<Conversao>,
}

/// Proposta de conversão de um arquivo sem cabeçalho em página: o que vai para o cabeçalho.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Conversao {
    pub tipo: TipoPagina,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pai: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub projeto: Option<String>,
    /// A pasta não indica o tipo: o usuário escolhe entre tarefa e parte (AD-041).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub escolher_tipo: bool,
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
    // Índices em `ws.avisos` dos arquivos sem cabeçalho (candidatos à conversão).
    let mut sem_cabecalho = Vec::new();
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
                    conversao: None,
                });
                continue;
            }
        };
        let caminho = entrada.path();
        if !entrada.file_type().is_file() || caminho.extension().and_then(|x| x.to_str()) != Some("md") {
            continue;
        }
        let rel = relativo(raiz, caminho);
        let texto = std::fs::read_to_string(caminho).map_err(|e| format!("não foi possível ler: {e}"));
        if matches!(&texto, Ok(t) if separar(t).0.is_none()) {
            sem_cabecalho.push(ws.avisos.len());
        }
        match texto.and_then(|t| interpretar_pagina(&rel, &t)) {
            Ok(pagina) => ws.paginas.push(pagina),
            Err(mensagem) => {
                ws.avisos.push(Aviso { caminho: rel, mensagem, tipo: TipoAviso::Problema, conversao: None })
            }
        }
    }
    resolver_ids_repetidos(raiz, &mut ws, data_de);
    propor_conversoes(&mut ws, &sem_cabecalho);
    ws.paginas.sort_by(|a, b| a.caminho.cmp(&b.caminho));
    ws.avisos.sort_by(|a, b| a.caminho.cmp(&b.caminho));
    Ok(ws)
}

/// Para cada arquivo sem cabeçalho, anexa a proposta de conversão ao aviso,
/// ou explica no aviso por que não dá para converter.
fn propor_conversoes(ws: &mut Workspace, sem_cabecalho: &[usize]) {
    let primarias: HashMap<&str, &str> = ws
        .paginas
        .iter()
        .filter(|p| p.tipo == TipoPagina::Primaria)
        .map(|p| (p.caminho.as_str(), p.id.as_str()))
        .collect();
    let mut propostas = Vec::new();
    for &i in sem_cabecalho {
        let aviso = &ws.avisos[i];
        propostas.push((i, deduzir_conversao(&aviso.caminho, |c| primarias.get(c).map(|s| s.to_string()))));
    }
    for (i, proposta) in propostas {
        match proposta {
            Ok(c) => ws.avisos[i].conversao = Some(c),
            Err(motivo) => ws.avisos[i].mensagem.push_str(&format!("; não dá para converter: {motivo}")),
        }
    }
}

/// Regra da conversão (AD-038): o tipo e a ligação vêm da pasta do arquivo.
/// - `projetos/<projeto>/_projeto.md` → página primária;
/// - `projetos/<projeto>/tarefas/<arquivo>.md` → tarefa isolada, ligada à primária;
/// - `projetos/<projeto>/partes/<arquivo>.md` → parte, ligada à primária.
/// - outro lugar dentro da pasta do projeto → o usuário escolhe tarefa ou parte (AD-041).
/// Fora da pasta de um projeto não há conversão. `id_da_primaria` recebe o caminho do `_projeto.md`.
/// Regra isolada aqui de propósito: as decisões podem mudar nos testes (AD-032).
pub fn deduzir_conversao(
    caminho: &str,
    id_da_primaria: impl Fn(&str) -> Option<String>,
) -> Result<Conversao, String> {
    let partes: Vec<&str> = caminho.split('/').collect();
    let (projeto, resto) = match partes.as_slice() {
        ["projetos", projeto, resto @ ..] if !resto.is_empty() => (*projeto, resto),
        _ => return Err("o arquivo não está dentro da pasta de um projeto".into()),
    };
    let (tipo, escolher_tipo) = match resto {
        ["_projeto.md"] => {
            return Ok(Conversao { tipo: TipoPagina::Primaria, pai: None, projeto: None, escolher_tipo: false })
        }
        ["tarefas", _] => (TipoPagina::Tarefa, false),
        ["partes", _] => (TipoPagina::Parte, false),
        _ => (TipoPagina::Tarefa, true),
    };
    let primaria = id_da_primaria(&format!("projetos/{projeto}/_projeto.md"))
        .ok_or("o projeto ainda não tem página primária válida (`_projeto.md`)")?;
    Ok(Conversao { tipo, pai: Some(primaria.clone()), projeto: Some(primaria), escolher_tipo })
}

/// Acrescenta o cabeçalho no início do texto. O texto existente fica byte a byte igual
/// (RN-07); a quebra de linha do cabeçalho segue a do arquivo e o BOM continua no início.
pub fn acrescentar_cabecalho(texto: &str, id: &str, c: &Conversao) -> String {
    let (bom, corpo) = match texto.strip_prefix('\u{feff}') {
        Some(resto) => ("\u{feff}", resto),
        None => ("", texto),
    };
    let nl = if corpo.contains("\r\n") { "\r\n" } else { "\n" };
    let tipo = match c.tipo {
        TipoPagina::Primaria => "primaria",
        TipoPagina::Parte => "parte",
        TipoPagina::Tarefa => "tarefa",
    };
    let mut cab = format!("---{nl}id: {id}{nl}tipo: {tipo}{nl}");
    if let Some(pai) = &c.pai {
        cab.push_str(&format!("pai: {pai}{nl}"));
    }
    if let Some(projeto) = &c.projeto {
        cab.push_str(&format!("projeto: {projeto}{nl}"));
    }
    format!("{bom}{cab}---{nl}{corpo}")
}

/// Converte em página um arquivo sem cabeçalho, depois da confirmação do usuário (AD-022, AD-038).
/// Devolve o `id` novo. Recusa caminhos fora de `projetos/` e arquivos que já têm cabeçalho.
pub fn converter_arquivo(raiz: &Path, caminho: &str, c: &Conversao) -> Result<String, String> {
    let seguro = caminho.starts_with("projetos/")
        && caminho.ends_with(".md")
        && !caminho.split(['/', '\\']).any(|p| p == ".." || p.is_empty());
    if !seguro {
        return Err(format!("caminho inválido: {caminho}"));
    }
    let e_projeto = caminho.split('/').count() == 3 && caminho.ends_with("/_projeto.md");
    if (c.tipo == TipoPagina::Primaria) != e_projeto {
        return Err("só o arquivo `_projeto.md` pode virar página primária, e ele só pode virar primária".into());
    }
    let arquivo = raiz.join(caminho);
    let texto = std::fs::read_to_string(&arquivo).map_err(|e| format!("não foi possível ler: {e}"))?;
    if separar(&texto).0.is_some() {
        return Err("o arquivo já tem cabeçalho".into());
    }
    let id = ulid::Ulid::new().to_string();
    std::fs::write(&arquivo, acrescentar_cabecalho(&texto, &id, c))
        .map_err(|e| format!("não foi possível gravar: {e}"))?;
    Ok(id)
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
                        conversao: None,
                    });
                }
                Err(erro) => {
                    fora.push(i);
                    ws.avisos.push(Aviso {
                        caminho,
                        mensagem: format!("id repetido em {original}; não foi possível gravar um id novo: {erro}"),
                        tipo: TipoAviso::Problema,
                        conversao: None,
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
        propriedades: c.propriedades,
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
        assert_eq!(p.propriedades, None);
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

    fn sem_primaria(_: &str) -> Option<String> {
        None
    }

    #[test]
    fn deduz_conversao_pela_pasta() {
        let primaria = |c: &str| (c == "projetos/video/_projeto.md").then(|| "01P".to_string());
        let ligada = |tipo| Conversao { tipo, pai: Some("01P".into()), projeto: Some("01P".into()), escolher_tipo: false };
        let a_escolher = Conversao { escolher_tipo: true, ..ligada(TipoPagina::Tarefa) };
        assert_eq!(deduzir_conversao("projetos/video/tarefas/Nota.md", primaria), Ok(ligada(TipoPagina::Tarefa)));
        assert_eq!(deduzir_conversao("projetos/video/partes/Roteiro.md", primaria), Ok(ligada(TipoPagina::Parte)));
        assert_eq!(
            deduzir_conversao("projetos/video/_projeto.md", sem_primaria),
            Ok(Conversao { tipo: TipoPagina::Primaria, pai: None, projeto: None, escolher_tipo: false })
        );
        assert!(deduzir_conversao("projetos/video/tarefas/Nota.md", sem_primaria).is_err());
        assert_eq!(deduzir_conversao("projetos/video/Solta.md", primaria), Ok(a_escolher.clone()));
        assert_eq!(deduzir_conversao("projetos/video/tarefas/sub/Nota.md", primaria), Ok(a_escolher));
        assert!(deduzir_conversao("projetos/Solta.md", primaria).is_err());
    }

    #[test]
    fn cabecalho_acrescentado_preserva_o_texto() {
        let c = Conversao { tipo: TipoPagina::Tarefa, pai: Some("01P".into()), projeto: Some("01P".into()), escolher_tipo: false };
        let lf = acrescentar_cabecalho("Nota solta.\n", "01N", &c);
        assert_eq!(lf, "---\nid: 01N\ntipo: tarefa\npai: 01P\nprojeto: 01P\n---\nNota solta.\n");
        let crlf = acrescentar_cabecalho("\u{feff}Linha 1\r\nLinha 2", "01N", &c);
        assert!(crlf.starts_with("\u{feff}---\r\nid: 01N\r\n"));
        assert!(crlf.ends_with("---\r\nLinha 1\r\nLinha 2"));
        let p = interpretar_pagina("projetos/video/tarefas/Nota solta.md", &lf).unwrap();
        assert_eq!((p.id.as_str(), p.tipo, p.projeto.as_str()), ("01N", TipoPagina::Tarefa, "01P"));
        let (_, corpo) = separar(&crlf);
        assert_eq!(corpo, "Linha 1\r\nLinha 2");
    }

    #[test]
    fn arquivo_sem_cabecalho_vira_pagina_apos_conversao() {
        let raiz = pasta_temporaria("converter");
        std::fs::create_dir_all(raiz.join("projetos/video/tarefas")).unwrap();
        std::fs::write(raiz.join("projetos/video/_projeto.md"), "---\nid: 01P\ntipo: primaria\n---\n").unwrap();
        std::fs::write(raiz.join("projetos/video/tarefas/Nota solta.md"), "Nota solta, sem cabeçalho.\n").unwrap();
        std::fs::write(raiz.join("projetos/video/Perdida.md"), "fora de tarefas/ e partes/\n").unwrap();
        std::fs::write(raiz.join("projetos/Sem projeto.md"), "na raiz de projetos/\n").unwrap();

        let ws = ler_workspace(&raiz).unwrap();
        assert_eq!(ws.paginas.len(), 1);
        let nota = ws.avisos.iter().find(|a| a.caminho.ends_with("Nota solta.md")).unwrap();
        let proposta = nota.conversao.clone().expect("deveria propor a conversão");
        assert_eq!(proposta.tipo, TipoPagina::Tarefa);
        assert!(!proposta.escolher_tipo);
        let perdida = ws.avisos.iter().find(|a| a.caminho.ends_with("Perdida.md")).unwrap();
        assert!(perdida.conversao.as_ref().is_some_and(|c| c.escolher_tipo));
        let solta = ws.avisos.iter().find(|a| a.caminho.ends_with("Sem projeto.md")).unwrap();
        assert!(solta.conversao.is_none() && solta.mensagem.contains("não dá para converter"));

        let id = converter_arquivo(&raiz, &nota.caminho, &proposta).unwrap();
        let texto = std::fs::read_to_string(raiz.join(&nota.caminho)).unwrap();
        assert!(texto.ends_with("---\nNota solta, sem cabeçalho.\n"));
        assert!(converter_arquivo(&raiz, &nota.caminho, &proposta).is_err(), "já tem cabeçalho");

        // Na pasta que não indica o tipo, vale o tipo escolhido pelo usuário (AD-041).
        let parte = Conversao { tipo: TipoPagina::Parte, escolher_tipo: false, ..perdida.conversao.clone().unwrap() };
        let primaria_errada = Conversao { tipo: TipoPagina::Primaria, ..parte.clone() };
        assert!(converter_arquivo(&raiz, &perdida.caminho, &primaria_errada).is_err());
        converter_arquivo(&raiz, &perdida.caminho, &parte).unwrap();

        let ws = ler_workspace(&raiz).unwrap();
        assert_eq!(ws.paginas.len(), 3);
        let tarefa = ws.paginas.iter().find(|p| p.id == id).unwrap();
        assert_eq!((tarefa.titulo.as_str(), tarefa.projeto.as_str()), ("Nota solta", "01P"));
        assert!(ws.paginas.iter().any(|p| p.titulo == "Perdida" && p.tipo == TipoPagina::Parte));
        std::fs::remove_dir_all(&raiz).unwrap();
    }

    #[test]
    fn converter_recusa_caminho_fora_de_projetos() {
        let c = Conversao { tipo: TipoPagina::Tarefa, pai: None, projeto: Some("01P".into()), escolher_tipo: false };
        let raiz = pasta_temporaria("converter-fora");
        for caminho in ["../fora.md", "projetos/../fora.md", "arquivos/x.md", "projetos/a/b.txt", "projetos//x.md"] {
            assert!(converter_arquivo(&raiz, caminho, &c).is_err(), "{caminho}");
        }
    }

    /// `mudancas-externas` CA-09 e CA-10: o app não guarda nada sobre as páginas; abrir de novo
    /// relê os arquivos e dá o mesmo resultado, e uma mudança no arquivo sempre vence.
    #[test]
    fn reabrir_rele_os_arquivos() {
        let raiz = pasta_temporaria("reabrir");
        std::fs::create_dir_all(raiz.join("projetos/video/tarefas")).unwrap();
        std::fs::write(raiz.join("projetos/video/_projeto.md"), "---\nid: 01P\ntipo: primaria\n---\n").unwrap();
        let tarefa = raiz.join("projetos/video/tarefas/Revisar.md");
        std::fs::write(&tarefa, "---\nid: 01T\ntipo: tarefa\nprojeto: 01P\nstatus: A fazer\n---\n").unwrap();

        let primeira = ler_workspace(&raiz).unwrap();
        assert_eq!(primeira, ler_workspace(&raiz).unwrap());

        std::fs::write(&tarefa, "---\nid: 01T\ntipo: tarefa\nprojeto: 01P\nstatus: Feito\n---\n").unwrap();
        let depois = ler_workspace(&raiz).unwrap();
        let status = depois.paginas.iter().find(|p| p.id == "01T").and_then(|p| p.status.clone());
        assert_eq!(status.as_deref(), Some("Feito"));
        std::fs::remove_dir_all(&raiz).unwrap();
    }

    /// Desempenho (AD-021, `mudancas-externas` CA-07): 5.000 páginas abertas em até 3 s.
    /// Fica fora do `cargo test` comum; o CI roda em passo próprio, com o tempo no log:
    /// `cargo test desempenho -- --ignored --nocapture`.
    #[test]
    #[ignore]
    fn desempenho_abre_5000_paginas_em_ate_3_segundos() {
        let raiz = pasta_temporaria("desempenho");
        gerar_5000_paginas(&raiz);

        let inicio = std::time::Instant::now();
        let ws = ler_workspace(&raiz).unwrap();
        let tempo = inicio.elapsed();
        std::fs::remove_dir_all(&raiz).unwrap();

        println!("DESEMPENHO: 5.000 páginas lidas em {} ms", tempo.as_millis());
        assert_eq!(ws.paginas.len(), 5000);
        assert!(ws.avisos.is_empty(), "{:?}", ws.avisos.first());
        assert!(tempo < std::time::Duration::from_secs(3), "levou {tempo:?}; o limite é 3 s (AD-021)");
    }

    /// Gera 20 projetos × (1 primária + 9 partes + 240 tarefas) = 5.000 páginas, com o mesmo
    /// texto em todas. A tarefa `01T00000000000000000000000` fica em
    /// `projetos/Projeto 00/tarefas/Tarefa 000.md`, com status "Em andamento".
    fn gerar_5000_paginas(raiz: &Path) {
        let corpo = "Texto de exemplo da página, com algumas palavras para ocupar espaço.\n".repeat(20);
        for p in 0..20 {
            let pasta = raiz.join(format!("projetos/Projeto {p:02}"));
            std::fs::create_dir_all(pasta.join("partes")).unwrap();
            std::fs::create_dir_all(pasta.join("tarefas")).unwrap();
            let primaria = format!("01P{p:023}");
            let texto = format!("---\nid: {primaria}\ntipo: primaria\n---\n{corpo}");
            std::fs::write(pasta.join("_projeto.md"), texto).unwrap();
            for k in 0..9 {
                let texto = format!(
                    "---\nid: 01R{p:02}{k:021}\ntipo: parte\npai: {primaria}\nprojeto: {primaria}\n\
                     colunas: [A fazer, Em andamento, Feito]\n---\n{corpo}"
                );
                std::fs::write(pasta.join(format!("partes/Parte {k}.md")), texto).unwrap();
            }
            for k in 0..240 {
                let texto = format!(
                    "---\nid: 01T{p:02}{k:021}\ntipo: tarefa\npai: 01R{p:02}{:021}\nprojeto: {primaria}\n\
                     coluna: Em andamento\nstatus: Em andamento\nprazo: 2026-12-31\nprioridade: Alta\n\
                     criado: 2026-12-01\ntags: [video, cliente]\n---\n{corpo}",
                    k % 9
                );
                std::fs::write(pasta.join(format!("tarefas/Tarefa {k:03}.md")), texto).unwrap();
            }
        }
    }

    /// `mudancas-externas` CA-01 a CA-04 e CA-11: o que outro programa faz nos arquivos aparece
    /// na releitura que a vigia dispara.
    #[test]
    fn mudancas_de_fora_aparecem_ao_reler() {
        let raiz = pasta_temporaria("de-fora");
        let video = raiz.join("projetos/video");
        std::fs::create_dir_all(video.join("partes")).unwrap();
        std::fs::create_dir_all(video.join("tarefas")).unwrap();
        std::fs::write(video.join("_projeto.md"), "---\nid: 01P\ntipo: primaria\n---\n").unwrap();
        std::fs::write(video.join("partes/Roteiro.md"), "---\nid: 01R\ntipo: parte\npai: 01P\nprojeto: 01P\n---\n").unwrap();
        let tarefa = video.join("tarefas/Revisar.md");
        let texto = "---\nid: 01T\ntipo: tarefa\npai: 01R\nprojeto: 01P\nstatus: A fazer\n---\nCorpo\n";
        std::fs::write(&tarefa, texto).unwrap();
        let pagina = |ws: &Workspace, id: &str| ws.paginas.iter().find(|p| p.id == id).map(|p| (p.caminho.clone(), p.status.clone(), p.pai.clone()));

        // CA-01: página nova criada por outro programa aparece.
        std::fs::write(video.join("tarefas/Nova.md"), "---\nid: 01N\ntipo: tarefa\npai: 01R\nprojeto: 01P\n---\n").unwrap();
        let ws = ler_workspace(&raiz).unwrap();
        assert!(pagina(&ws, "01N").is_some());

        // CA-02: status mudado de fora aparece.
        std::fs::write(&tarefa, texto.replace("A fazer", "Feito")).unwrap();
        let ws = ler_workspace(&raiz).unwrap();
        assert_eq!(pagina(&ws, "01T").unwrap().1.as_deref(), Some("Feito"));

        // CA-03: página apagada some.
        std::fs::remove_file(video.join("tarefas/Nova.md")).unwrap();
        let ws = ler_workspace(&raiz).unwrap();
        assert!(pagina(&ws, "01N").is_none());
        assert_eq!(ws.paginas.len(), 3);

        // CA-04: renomeada continua a mesma página, ligada à mesma parte.
        let renomeada = video.join("tarefas/Revisar roteiro final.md");
        std::fs::rename(&tarefa, &renomeada).unwrap();
        let ws = ler_workspace(&raiz).unwrap();
        let (caminho, _, pai) = pagina(&ws, "01T").unwrap();
        assert_eq!(caminho, "projetos/video/tarefas/Revisar roteiro final.md");
        assert_eq!(pai.as_deref(), Some("01R"));
        assert_eq!(ws.paginas.len(), 3);
        assert!(ws.avisos.is_empty(), "{:?}", ws.avisos.first());

        // CA-11: cabeçalho apagado vira arquivo com problema.
        std::fs::write(&renomeada, "Corpo\n").unwrap();
        let ws = ler_workspace(&raiz).unwrap();
        assert!(pagina(&ws, "01T").is_none());
        let aviso = ws.avisos.iter().find(|a| a.caminho.ends_with("Revisar roteiro final.md")).unwrap();
        assert_eq!(aviso.tipo, TipoAviso::Problema);

        std::fs::remove_dir_all(&raiz).unwrap();
    }

    /// Desempenho (AD-021, `mudancas-externas` CA-08): com 5.000 páginas abertas, uma mudança de
    /// fora aparece em até 2 s, contando a vigia, a espera da rajada e a releitura completa.
    #[test]
    #[ignore]
    fn desempenho_reflete_mudanca_em_ate_2_segundos() {
        let raiz = pasta_temporaria("desempenho-vigia");
        gerar_5000_paginas(&raiz);
        let (tx, rx) = std::sync::mpsc::channel();
        let raiz_vigiada = raiz.clone();
        let vigia = crate::vigia::vigiar(&raiz, move || {
            let _ = tx.send(ler_workspace(&raiz_vigiada));
        })
        .unwrap();

        let tarefa = raiz.join("projetos/Projeto 00/tarefas/Tarefa 000.md");
        let texto = std::fs::read_to_string(&tarefa).unwrap().replacen("status: Em andamento", "status: Feito", 1);
        let inicio = std::time::Instant::now();
        std::fs::write(&tarefa, texto).unwrap();

        let limite = std::time::Duration::from_secs(2);
        let mut refletiu = false;
        while let Ok(ws) = rx.recv_timeout(limite.saturating_sub(inicio.elapsed())) {
            let ws = ws.unwrap();
            let status = ws.paginas.iter().find(|p| p.id == "01T00000000000000000000000").and_then(|p| p.status.clone());
            if status.as_deref() == Some("Feito") {
                refletiu = true;
                break;
            }
        }
        let tempo = inicio.elapsed();
        drop(vigia);
        std::fs::remove_dir_all(&raiz).unwrap();

        println!("DESEMPENHO: mudança refletida em {} ms com 5.000 páginas", tempo.as_millis());
        assert!(refletiu && tempo < limite, "levou {tempo:?}; o limite é 2 s (AD-021)");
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
