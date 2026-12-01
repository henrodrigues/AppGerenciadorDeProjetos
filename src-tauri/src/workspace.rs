//! Leitura do workspace: encontra as páginas (.md) dentro de `projetos/`.
//! Etapa 1 da especificação. O índice SQLite e o vigia de arquivos entram depois.

use serde::Serialize;
use std::path::{Path, PathBuf};
use walkdir::WalkDir;

#[derive(Debug, Serialize, PartialEq)]
pub struct ArquivoPagina {
    /// Caminho relativo à raiz do workspace, sempre com `/`.
    pub caminho: String,
    /// Texto do cabeçalho (frontmatter) entre as linhas `---`, se houver.
    pub frontmatter: Option<String>,
}

/// Lista todas as páginas `.md` em `<raiz>/projetos`, ignorando pastas ocultas.
pub fn listar_paginas(raiz: &Path) -> Result<Vec<ArquivoPagina>, String> {
    let projetos = raiz.join("projetos");
    if !projetos.is_dir() {
        return Err(format!("Pasta não encontrada: {}", projetos.display()));
    }
    let mut paginas = Vec::new();
    let entradas = WalkDir::new(&projetos)
        .into_iter()
        .filter_entry(|e| !e.file_name().to_string_lossy().starts_with('.'));
    for entrada in entradas {
        let entrada = entrada.map_err(|e| e.to_string())?;
        let caminho: PathBuf = entrada.path().to_path_buf();
        if caminho.extension().and_then(|x| x.to_str()) != Some("md") {
            continue;
        }
        let texto = std::fs::read_to_string(&caminho).map_err(|e| e.to_string())?;
        let relativo = caminho
            .strip_prefix(raiz)
            .unwrap_or(&caminho)
            .to_string_lossy()
            .replace('\\', "/");
        paginas.push(ArquivoPagina {
            caminho: relativo,
            frontmatter: extrair_frontmatter(&texto),
        });
    }
    paginas.sort_by(|a, b| a.caminho.cmp(&b.caminho));
    Ok(paginas)
}

/// Devolve o texto entre o primeiro `---` (na 1ª linha) e o `---` seguinte.
pub fn extrair_frontmatter(texto: &str) -> Option<String> {
    let texto = texto.strip_prefix('\u{feff}').unwrap_or(texto);
    let mut linhas = texto.lines();
    if linhas.next()?.trim_end() != "---" {
        return None;
    }
    let mut cabecalho = Vec::new();
    for linha in linhas {
        if linha.trim_end() == "---" {
            return Some(cabecalho.join("\n"));
        }
        cabecalho.push(linha);
    }
    None
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn extrai_cabecalho() {
        let t = "---\nid: 01ABC\ntipo: parte\n---\n# Montagem\n";
        assert_eq!(extrair_frontmatter(t).as_deref(), Some("id: 01ABC\ntipo: parte"));
    }

    #[test]
    fn sem_cabecalho() {
        assert_eq!(extrair_frontmatter("# Só texto\n"), None);
        assert_eq!(extrair_frontmatter("---\nid: aberto"), None);
    }

    #[test]
    fn lista_paginas_do_workspace() {
        let raiz = std::env::temp_dir().join(format!("teia-teste-{}", std::process::id()));
        let pasta = raiz.join("projetos/video/partes");
        std::fs::create_dir_all(&pasta).unwrap();
        std::fs::create_dir_all(raiz.join("projetos/.oculta")).unwrap();
        std::fs::write(raiz.join("projetos/video/_projeto.md"), "---\ntipo: primaria\n---\n").unwrap();
        std::fs::write(pasta.join("montagem.md"), "# sem cabeçalho").unwrap();
        std::fs::write(pasta.join("foto.jpg"), "x").unwrap();
        std::fs::write(raiz.join("projetos/.oculta/x.md"), "x").unwrap();

        let paginas = listar_paginas(&raiz).unwrap();
        std::fs::remove_dir_all(&raiz).unwrap();

        assert_eq!(paginas.len(), 2);
        assert_eq!(paginas[0].caminho, "projetos/video/_projeto.md");
        assert_eq!(paginas[0].frontmatter.as_deref(), Some("tipo: primaria"));
        assert_eq!(paginas[1].caminho, "projetos/video/partes/montagem.md");
        assert_eq!(paginas[1].frontmatter, None);
    }
}
