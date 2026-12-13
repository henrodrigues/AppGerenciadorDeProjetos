//! Leitura do workspace: encontra as páginas (.md) dentro de `projetos/` e
//! interpreta o cabeçalho (frontmatter YAML) de cada uma no modelo `Pagina`.
//! Etapa 1 da especificação. O índice SQLite e o vigia de arquivos entram depois.

use serde::{Deserialize, Serialize};
use std::path::Path;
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

/// Arquivo `.md` que não pôde ser lido como página, e o motivo.
#[derive(Debug, Serialize, PartialEq)]
pub struct Aviso {
    pub caminho: String,
    pub mensagem: String,
}

#[derive(Debug, Serialize, PartialEq, Default)]
pub struct Workspace {
    pub paginas: Vec<Pagina>,
    pub avisos: Vec<Aviso>,
}

/// Lê todas as páginas `.md` em `<raiz>/projetos`, ignorando pastas e arquivos ocultos.
/// Um arquivo com problema vira aviso e não impede a leitura dos demais.
pub fn ler_workspace(raiz: &Path) -> Result<Workspace, String> {
    let projetos = raiz.join("projetos");
    if !projetos.is_dir() {
        return Err(format!("Pasta não encontrada: {}", projetos.display()));
    }
    let mut ws = Workspace::default();
    let entradas = WalkDir::new(&projetos)
        .into_iter()
        .filter_entry(|e| !e.file_name().to_string_lossy().starts_with('.'));
    for entrada in entradas {
        let entrada = entrada.map_err(|e| e.to_string())?;
        let caminho = entrada.path();
        if !entrada.file_type().is_file() || caminho.extension().and_then(|x| x.to_str()) != Some("md") {
            continue;
        }
        let relativo = caminho
            .strip_prefix(raiz)
            .unwrap_or(caminho)
            .to_string_lossy()
            .replace('\\', "/");
        let resultado = std::fs::read_to_string(caminho)
            .map_err(|e| format!("não foi possível ler: {e}"))
            .and_then(|texto| interpretar_pagina(&relativo, &texto));
        match resultado {
            Ok(pagina) => ws.paginas.push(pagina),
            Err(mensagem) => ws.avisos.push(Aviso { caminho: relativo, mensagem }),
        }
    }
    ws.paginas.sort_by(|a, b| a.caminho.cmp(&b.caminho));
    ws.avisos.sort_by(|a, b| a.caminho.cmp(&b.caminho));
    Ok(ws)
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
}
