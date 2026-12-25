//! Imagens das páginas (`editor-de-pagina` RF-03). A imagem inserida é copiada para
//! `arquivos/<projeto>/` (AD-034) e a página aponta para ela por um caminho relativo, que o
//! Obsidian e outros editores de Markdown também entendem.

use crate::criar::nome_valido;
use crate::editar::arquivo_da_pagina;
use std::path::{Component, Path, PathBuf};

/// Formatos aceitos e o tipo usado para mostrar a imagem no editor.
const FORMATOS: [(&str, &str); 8] = [
    ("png", "image/png"),
    ("jpg", "image/jpeg"),
    ("jpeg", "image/jpeg"),
    ("gif", "image/gif"),
    ("webp", "image/webp"),
    ("svg", "image/svg+xml"),
    ("bmp", "image/bmp"),
    ("avif", "image/avif"),
];

/// Copia a imagem para `arquivos/<projeto>/` e devolve o caminho dela relativo à página.
/// `dados` vem da interface em base64. Nome repetido ganha `-2`, `-3`… e nada é sobrescrito.
pub fn gravar_imagem(raiz: &Path, caminho: &str, nome: &str, dados: &str) -> Result<String, String> {
    arquivo_da_pagina(raiz, caminho)?;
    let projeto = caminho.split('/').nth(1).ok_or("página fora de um projeto")?;
    let (base, ext) = separar_extensao(nome);
    let ext = ext.to_lowercase();
    if tipo_da_imagem(&ext).is_none() {
        return Err(format!("\"{nome}\" não é uma imagem que o Teia aceita (png, jpg, gif, webp, svg, bmp, avif)."));
    }
    let base = nome_valido(base).unwrap_or_else(|_| "imagem".into()).replace(' ', "-");
    let bytes = de_base64(dados).ok_or("a imagem chegou corrompida")?;
    let pasta = raiz.join("arquivos").join(projeto);
    std::fs::create_dir_all(&pasta).map_err(|e| format!("não foi possível criar a pasta de arquivos: {e}"))?;
    let mut final_ = format!("{base}.{ext}");
    let mut n = 2;
    loop {
        match std::fs::OpenOptions::new().write(true).create_new(true).open(pasta.join(&final_)) {
            Ok(mut f) => {
                use std::io::Write;
                if let Err(e) = f.write_all(&bytes) {
                    drop(f);
                    let _ = std::fs::remove_file(pasta.join(&final_));
                    return Err(format!("não foi possível gravar a imagem: {e}"));
                }
                break;
            }
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {
                final_ = format!("{base}-{n}.{ext}");
                n += 1;
            }
            Err(e) => return Err(format!("não foi possível gravar a imagem: {e}")),
        }
    }
    let subir = "../".repeat(caminho.split('/').count() - 1);
    Ok(format!("{subir}arquivos/{projeto}/{final_}"))
}

/// Lê uma imagem apontada pela página e devolve um `data:` URL para o editor mostrar.
/// Só lê arquivos de imagem dentro do workspace.
pub fn ler_imagem(raiz: &Path, caminho: &str, url: &str) -> Result<String, String> {
    arquivo_da_pagina(raiz, caminho)?;
    let pasta_da_pagina = Path::new(caminho).parent().unwrap_or(Path::new(""));
    let candidatos = [url.to_string(), decodificar_url(url)];
    for c in candidatos.iter() {
        let Some(relativo) = normalizar(&pasta_da_pagina.join(c)) else { continue };
        let arquivo = raiz.join(&relativo);
        let ext = arquivo.extension().and_then(|e| e.to_str()).unwrap_or("").to_lowercase();
        let Some(tipo) = tipo_da_imagem(&ext) else { continue };
        if let Ok(bytes) = std::fs::read(&arquivo) {
            return Ok(format!("data:{tipo};base64,{}", para_base64(&bytes)));
        }
    }
    Err(format!("imagem não encontrada: {url}"))
}

fn tipo_da_imagem(ext: &str) -> Option<&'static str> {
    FORMATOS.iter().find(|(e, _)| *e == ext).map(|(_, t)| *t)
}

fn separar_extensao(nome: &str) -> (&str, &str) {
    let nome = nome.rsplit(['/', '\\']).next().unwrap_or(nome);
    match nome.rfind('.') {
        Some(i) if i > 0 => (&nome[..i], &nome[i + 1..]),
        _ => (nome, ""),
    }
}

/// Resolve `..` e `.` sem sair da raiz do workspace. `None` se o caminho escapa dela.
fn normalizar(p: &Path) -> Option<PathBuf> {
    let mut partes: Vec<&std::ffi::OsStr> = Vec::new();
    for c in p.components() {
        match c {
            Component::Normal(s) => partes.push(s),
            Component::CurDir => {}
            Component::ParentDir => {
                partes.pop()?;
            }
            _ => return None,
        }
    }
    Some(partes.iter().collect())
}

/// Desfaz `%20` e afins, para caminhos escritos por outros editores.
fn decodificar_url(url: &str) -> String {
    let b = url.as_bytes();
    let mut saida = Vec::with_capacity(b.len());
    let mut i = 0;
    while i < b.len() {
        if b[i] == b'%' && i + 2 < b.len() {
            let hex = |c: u8| (c as char).to_digit(16);
            if let (Some(a), Some(z)) = (hex(b[i + 1]), hex(b[i + 2])) {
                saida.push((a * 16 + z) as u8);
                i += 3;
                continue;
            }
        }
        saida.push(b[i]);
        i += 1;
    }
    String::from_utf8(saida).unwrap_or_else(|_| url.to_string())
}

const ALFABETO: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

fn para_base64(bytes: &[u8]) -> String {
    let mut s = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for bloco in bytes.chunks(3) {
        let n = (bloco[0] as u32) << 16 | (*bloco.get(1).unwrap_or(&0) as u32) << 8 | *bloco.get(2).unwrap_or(&0) as u32;
        for i in 0..4 {
            if i <= bloco.len() {
                s.push(ALFABETO[(n >> (18 - 6 * i) & 63) as usize] as char);
            } else {
                s.push('=');
            }
        }
    }
    s
}

fn de_base64(texto: &str) -> Option<Vec<u8>> {
    let limpo: Vec<u8> = texto.bytes().filter(|c| !c.is_ascii_whitespace()).collect();
    let sem_preenchimento = limpo.strip_suffix(b"==").or_else(|| limpo.strip_suffix(b"=")).unwrap_or(&limpo);
    let mut saida = Vec::with_capacity(limpo.len() / 4 * 3);
    let mut acc: u32 = 0;
    let mut bits = 0;
    for &c in sem_preenchimento {
        let v = ALFABETO.iter().position(|&a| a == c)? as u32;
        acc = acc << 6 | v;
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            saida.push((acc >> bits & 0xff) as u8);
        }
    }
    Some(saida)
}

#[cfg(test)]
mod testes {
    use super::*;

    fn workspace(nome: &str) -> PathBuf {
        let r = std::env::temp_dir().join(format!("teia-imagens-{nome}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&r);
        std::fs::create_dir_all(r.join("projetos/Meu projeto/tarefas")).unwrap();
        std::fs::write(r.join("projetos/Meu projeto/_projeto.md"), "---\nid: a\ntipo: primaria\n---\n").unwrap();
        std::fs::write(r.join("projetos/Meu projeto/tarefas/t.md"), "---\nid: b\ntipo: tarefa\n---\n").unwrap();
        r
    }

    #[test]
    fn base64_de_ida_e_volta() {
        for dados in [&b""[..], b"a", b"ab", b"abc", b"abcd", &[0u8, 255, 128, 7, 9]] {
            assert_eq!(de_base64(&para_base64(dados)).unwrap(), dados);
        }
        assert_eq!(para_base64(b"Teia"), "VGVpYQ==");
        assert!(de_base64("@@").is_none());
    }

    #[test]
    fn copia_a_imagem_para_arquivos_do_projeto() {
        // CA-03: a cópia fica em arquivos/<projeto>/ e a página aponta para ela.
        let r = workspace("copia");
        let dados = para_base64(&[137, 80, 78, 71, 1, 2, 3]);
        let url = gravar_imagem(&r, "projetos/Meu projeto/tarefas/t.md", "Foto da obra.PNG", &dados).unwrap();
        let de_novo = gravar_imagem(&r, "projetos/Meu projeto/tarefas/t.md", "Foto da obra.png", &dados).unwrap();
        let da_primaria = gravar_imagem(&r, "projetos/Meu projeto/_projeto.md", "a:b.gif", &dados).unwrap();
        let copia = std::fs::read(r.join("arquivos/Meu projeto/Foto-da-obra.png")).unwrap();
        let lida = ler_imagem(&r, "projetos/Meu projeto/tarefas/t.md", &url).unwrap();
        let codificada = ler_imagem(&r, "projetos/Meu projeto/tarefas/t.md", "../../../arquivos/Meu%20projeto/Foto-da-obra.png");
        let nao_imagem = gravar_imagem(&r, "projetos/Meu projeto/_projeto.md", "nota.txt", &dados);
        let fora = ler_imagem(&r, "projetos/Meu projeto/_projeto.md", "../../../segredo.png");
        std::fs::remove_dir_all(&r).unwrap();
        assert_eq!(url, "../../../arquivos/Meu projeto/Foto-da-obra.png");
        assert_eq!(de_novo, "../../../arquivos/Meu projeto/Foto-da-obra-2.png", "não sobrescreve");
        assert_eq!(da_primaria, "../../arquivos/Meu projeto/ab.gif");
        assert_eq!(copia, [137, 80, 78, 71, 1, 2, 3]);
        assert_eq!(lida, format!("data:image/png;base64,{dados}"));
        assert!(codificada.is_ok(), "aceita %20 escrito por outros editores");
        assert!(nao_imagem.is_err());
        assert!(fora.is_err(), "não lê fora do workspace");
    }
}
