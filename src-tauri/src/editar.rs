//! Editar uma página pelo painel de propriedades (`editor-de-pagina` RF-05, RF-07).
//! Gravar muda só a linha da propriedade no cabeçalho; todo o resto do arquivo fica byte a
//! byte igual (AD-013). Trocar o título renomeia o arquivo (AD-025, AD-033). Tarefa isolada
//! vira parte e vai para `partes/` (AD-049).

use crate::criar::{data_valida, nome_valido};
use crate::workspace::{TipoPagina, interpretar_pagina, separar};
use serde::Deserialize;
use std::path::{Path, PathBuf};

/// Propriedades editáveis pelo app. `id` (AD-004), `tipo` (só por `virar_parte`), `pai`, `projeto` e
/// `coluna` ficam de fora. `colunas` (Kanban da parte, AD-051) só vale em partes.
pub const EDITAVEIS: [&str; 5] = ["status", "prioridade", "prazo", "tags", "colunas"];

/// Valor vindo da interface: texto (status, prioridade, prazo) ou lista (tags).
#[derive(Debug, Clone, Deserialize, PartialEq)]
#[serde(untagged)]
pub enum Valor {
    Texto(String),
    Lista(Vec<String>),
}

/// Grava uma propriedade da página. Valor vazio (ou `None`) tira a propriedade do cabeçalho.
pub fn gravar_propriedade(raiz: &Path, caminho: &str, campo: &str, valor: Option<&Valor>) -> Result<(), String> {
    let arquivo = arquivo_da_pagina(raiz, caminho)?;
    let linha = valor_em_yaml(campo, valor)?;
    let texto = std::fs::read_to_string(&arquivo).map_err(|e| format!("não foi possível ler: {e}"))?;
    if campo == "colunas" && interpretar_pagina(caminho, &texto)?.tipo != TipoPagina::Parte {
        return Err("só partes têm colunas de Kanban".into());
    }
    let novo = trocar_propriedade(&texto, campo, linha.as_deref()).ok_or("a página não tem cabeçalho")?;
    // Confere antes de gravar: a página continua válida e com o valor pedido.
    interpretar_pagina(caminho, &novo).map_err(|e| format!("o valor deixaria a página inválida: {e}"))?;
    if novo != texto {
        std::fs::write(&arquivo, novo).map_err(|e| format!("não foi possível gravar: {e}"))?;
    }
    Ok(())
}

/// Renomeia a página para o novo título e devolve o caminho novo, relativo à raiz.
/// O título da primária é o nome da pasta do projeto; renomear projeto fica fora do M1.
pub fn renomear_pagina(raiz: &Path, caminho: &str, titulo: &str) -> Result<String, String> {
    let arquivo = arquivo_da_pagina(raiz, caminho)?;
    if caminho.ends_with("/_projeto.md") {
        return Err("O título do projeto é o nome da pasta; renomear projetos ainda não é possível.".into());
    }
    let nome = format!("{}.md", nome_valido(titulo)?);
    if nome.eq_ignore_ascii_case("_projeto.md") {
        return Err("Esse nome é reservado para a página do projeto.".into());
    }
    let (pasta_rel, atual) = caminho.rsplit_once('/').ok_or("caminho inválido")?;
    if nome == atual {
        return Ok(caminho.to_string());
    }
    let destino = arquivo.with_file_name(&nome);
    // No Windows, "roteiro.md" e "Roteiro.md" são o mesmo arquivo: só a caixa muda.
    let mesma_pagina = nome.to_lowercase() == atual.to_lowercase();
    if destino.exists() && !mesma_pagina {
        return Err(format!("Já existe uma página chamada \"{}\" nesta pasta.", nome.trim_end_matches(".md")));
    }
    std::fs::rename(&arquivo, &destino).map_err(|e| format!("não foi possível renomear: {e}"))?;
    Ok(format!("{pasta_rel}/{nome}"))
}

/// Transforma uma tarefa em parte (`marcar-parte-tarefa`, AD-049; `parte-aninhada`, AD-054):
/// grava `tipo: parte` e move o arquivo de `tarefas/` para `partes/` do mesmo projeto. A tarefa
/// precisa estar ligada à primária (vira secundária) ou a uma parte (vira subparte). Devolve o
/// caminho novo.
/// `id`, ligações, demais propriedades e corpo ficam iguais (RN-02); nada é sobrescrito (RN-03).
pub fn virar_parte(raiz: &Path, caminho: &str) -> Result<String, String> {
    let arquivo = arquivo_da_pagina(raiz, caminho)?;
    let texto = std::fs::read_to_string(&arquivo).map_err(|e| format!("não foi possível ler: {e}"))?;
    let pagina = interpretar_pagina(caminho, &texto)?;
    match pagina.tipo {
        TipoPagina::Tarefa => {}
        TipoPagina::Parte => return Err("Esta página já é uma parte.".into()),
        TipoPagina::Primaria => return Err("A página do projeto não pode virar parte.".into()),
    }
    // O pai precisa ser a primária ou uma parte do mesmo projeto (RN-04, AD-054).
    let projeto = caminho.split('/').nth(1).ok_or("caminho inválido")?;
    let primaria = format!("projetos/{projeto}/_projeto.md");
    let texto_primaria = std::fs::read_to_string(raiz.join(&primaria))
        .map_err(|_| format!("página do projeto não encontrada: {primaria}"))?;
    let id_primaria = interpretar_pagina(&primaria, &texto_primaria)?.id;
    let pai = pagina.pai.as_deref().ok_or("A tarefa não está ligada a nada (falta o campo `pai`).")?;
    if pai != id_primaria && !e_parte_do_projeto(raiz, projeto, pai) {
        return Err("Só tarefas ligadas à página do projeto ou a uma parte podem virar parte.".into());
    }

    let nome = caminho.rsplit('/').next().ok_or("caminho inválido")?;
    let destino_rel = format!("projetos/{projeto}/partes/{nome}");
    let novo = trocar_propriedade(&texto, "tipo", Some("parte")).ok_or("a página não tem cabeçalho")?;
    interpretar_pagina(&destino_rel, &novo).map_err(|e| format!("a página ficaria inválida: {e}"))?;

    let pasta = raiz.join("projetos").join(projeto).join("partes");
    std::fs::create_dir_all(&pasta).map_err(|e| format!("não foi possível criar a pasta partes: {e}"))?;
    let destino = pasta.join(nome);
    // create_new: se já existe uma parte com esse nome, nada muda (RN-03).
    let mut f = match std::fs::OpenOptions::new().write(true).create_new(true).open(&destino) {
        Ok(f) => f,
        Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {
            return Err(format!(
                "Já existe uma parte chamada \"{}\" neste projeto. Renomeie uma das duas antes.",
                nome.trim_end_matches(".md")
            ));
        }
        Err(e) => return Err(format!("não foi possível criar a parte: {e}")),
    };
    use std::io::Write;
    let gravou = f.write_all(novo.as_bytes()).and_then(|_| f.sync_all());
    drop(f);
    if let Err(e) = gravou.and_then(|_| std::fs::remove_file(&arquivo)) {
        let _ = std::fs::remove_file(&destino); // volta ao estado de antes
        return Err(format!("não foi possível mover a página: {e}"));
    }
    Ok(destino_rel)
}

/// Diz se `id` é uma parte em `projetos/<projeto>/partes/`.
fn e_parte_do_projeto(raiz: &Path, projeto: &str, id: &str) -> bool {
    let Ok(itens) = std::fs::read_dir(raiz.join("projetos").join(projeto).join("partes")) else {
        return false;
    };
    itens.flatten().any(|item| {
        let nome = item.file_name().to_string_lossy().into_owned();
        let rel = format!("projetos/{projeto}/partes/{nome}");
        nome.ends_with(".md")
            && std::fs::read_to_string(item.path())
                .ok()
                .and_then(|t| interpretar_pagina(&rel, &t).ok())
                .is_some_and(|p| p.id == id && p.tipo == TipoPagina::Parte)
    })
}

/// Conteúdo da página (o que vem depois do cabeçalho), com quebras de linha `\n` e sem BOM,
/// pronto para o editor (`editor-de-pagina` RF-01).
pub fn ler_corpo(raiz: &Path, caminho: &str) -> Result<String, String> {
    let arquivo = arquivo_da_pagina(raiz, caminho)?;
    let texto = std::fs::read_to_string(&arquivo).map_err(|e| format!("não foi possível ler: {e}"))?;
    let (cabecalho, corpo) = separar(&texto);
    cabecalho.ok_or("a página não tem cabeçalho")?;
    Ok(corpo.replace("\r\n", "\n"))
}

/// Grava o conteúdo vindo do editor (RF-04). O cabeçalho fica byte a byte igual (AD-013) e o
/// conteúdo segue as quebras de linha que o arquivo já usava. Devolve `true` se gravou.
pub fn gravar_corpo(raiz: &Path, caminho: &str, corpo: &str) -> Result<bool, String> {
    let arquivo = arquivo_da_pagina(raiz, caminho)?;
    let texto = std::fs::read_to_string(&arquivo).map_err(|e| format!("não foi possível ler: {e}"))?;
    let novo = trocar_corpo(&texto, corpo).ok_or("a página não tem cabeçalho")?;
    if novo == texto {
        return Ok(false);
    }
    std::fs::write(&arquivo, novo).map_err(|e| format!("não foi possível gravar: {e}"))?;
    Ok(true)
}

/// Troca só o corpo: tudo até o `---` que fecha o cabeçalho continua igual.
pub fn trocar_corpo(texto: &str, corpo: &str) -> Option<String> {
    let (cabecalho, atual) = separar(texto);
    cabecalho?;
    let prefixo = &texto[..texto.len() - atual.len()];
    let crlf = prefixo.contains("\r\n");
    let corpo = corpo.replace("\r\n", "\n");
    let corpo = if crlf { corpo.replace('\n', "\r\n") } else { corpo };
    // Cabeçalho que termina sem quebra de linha (`---` no fim do arquivo) ganha uma antes do corpo.
    let junta = if !corpo.is_empty() && !prefixo.ends_with('\n') { if crlf { "\r\n" } else { "\n" } } else { "" };
    Some(format!("{prefixo}{junta}{corpo}"))
}

pub(crate) fn arquivo_da_pagina(raiz: &Path, caminho: &str) -> Result<PathBuf, String> {
    let seguro = caminho.starts_with("projetos/")
        && caminho.ends_with(".md")
        && !caminho.split(['/', '\\']).any(|p| p == ".." || p.is_empty());
    let arquivo = raiz.join(caminho);
    if !seguro || !arquivo.is_file() {
        return Err(format!("página não encontrada: {caminho}"));
    }
    Ok(arquivo)
}

/// Valor pronto para o cabeçalho, ou `None` para tirar a propriedade.
pub(crate) fn valor_em_yaml(campo: &str, valor: Option<&Valor>) -> Result<Option<String>, String> {
    if !EDITAVEIS.contains(&campo) {
        return Err(format!("a propriedade `{campo}` não pode ser editada aqui"));
    }
    match (campo, valor) {
        (_, None) => Ok(None),
        ("tags" | "colunas", Some(Valor::Lista(itens))) => {
            let itens: Vec<String> =
                itens.iter().map(|t| uma_linha(t)).filter(|t| !t.is_empty()).map(|t| texto_yaml(&t, true)).collect();
            Ok((!itens.is_empty()).then(|| format!("[{}]", itens.join(", "))))
        }
        ("tags" | "colunas", _) => Err(format!("`{campo}` precisa ser uma lista")),
        (_, Some(Valor::Texto(t))) => {
            let t = uma_linha(t);
            if t.is_empty() {
                return Ok(None);
            }
            if campo == "prazo" && !data_valida(&t) {
                return Err(format!("prazo inválido: {t} (use AAAA-MM-DD)"));
            }
            Ok(Some(texto_yaml(&t, false)))
        }
        (_, Some(Valor::Lista(_))) => Err(format!("`{campo}` precisa ser um texto")),
    }
}

fn uma_linha(t: &str) -> String {
    t.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Texto simples quando o YAML aceita; senão, entre aspas duplas. Dentro de `[...]`, vírgulas
/// e colchetes também pedem aspas.
fn texto_yaml(t: &str, em_lista: bool) -> String {
    let especial = |c: char| matches!(c, ':' | '#' | '"' | '\'' | '\\') || (em_lista && matches!(c, ',' | '[' | ']' | '{' | '}'));
    let inicio_especial = t.starts_with(|c: char| "-?[]{}!&*|>%@`,".contains(c));
    let parece_outro_tipo = serde_yaml::from_str::<serde_yaml::Value>(t).map_or(true, |v| !v.is_string());
    if t.contains(especial) || inicio_especial || parece_outro_tipo {
        serde_json::to_string(t).expect("texto vira JSON")
    } else {
        t.to_string()
    }
}

/// Troca, inclui ou tira (`valor = None`) uma propriedade do cabeçalho, mexendo só nas linhas
/// dela. Linhas de continuação (lista em bloco, por exemplo) saem junto. Sem cabeçalho: `None`.
pub fn trocar_propriedade(texto: &str, campo: &str, valor: Option<&str>) -> Option<String> {
    let (bom, resto) = match texto.strip_prefix('\u{feff}') {
        Some(r) => ("\u{feff}", r),
        None => ("", texto),
    };
    let linhas: Vec<&str> = resto.split_inclusive('\n').collect();
    if linhas.first()?.trim_end() != "---" {
        return None;
    }
    let fim = 1 + linhas[1..].iter().position(|l| l.trim_end() == "---")?;
    let nl = if linhas[0].ends_with("\r\n") { "\r\n" } else { "\n" };
    let nova = valor.map(|v| format!("{campo}: {v}{nl}"));

    let chave = |l: &str| l.split_once(':').map(|(k, _)| k) == Some(campo);
    let mut saida: Vec<String> = Vec::with_capacity(linhas.len() + 1);
    let mut i = 0;
    let mut trocou = false;
    while i < linhas.len() {
        let l = linhas[i];
        if i > 0 && i < fim && !trocou && chave(l) {
            trocou = true;
            if let Some(n) = &nova {
                saida.push(n.clone());
            }
            i += 1;
            while i < fim && (linhas[i].starts_with([' ', '\t']) || linhas[i].starts_with("- ")) {
                i += 1;
            }
            continue;
        }
        if i == fim && !trocou {
            if let Some(n) = &nova {
                saida.push(n.clone());
            }
        }
        saida.push(l.to_string());
        i += 1;
    }
    Some(format!("{bom}{}", saida.concat()))
}

#[cfg(test)]
mod testes {
    use super::*;

    const PAGINA: &str = "---\nid: 01T\ntipo: tarefa\nprojeto: 01P\nstatus: A fazer # comentário\nautor: Ana\ntags:\n  - roteiro\n  - cliente\n---\n# Corpo\n\nstatus: isto é corpo\n";

    #[test]
    fn troca_so_a_linha_da_propriedade() {
        let novo = trocar_propriedade(PAGINA, "status", Some("Feito")).unwrap();
        assert_eq!(novo, PAGINA.replace("status: A fazer # comentário", "status: Feito"));
    }

    #[test]
    fn lista_em_bloco_sai_inteira() {
        let novo = trocar_propriedade(PAGINA, "tags", Some("[roteiro]")).unwrap();
        assert_eq!(novo, PAGINA.replace("tags:\n  - roteiro\n  - cliente\n", "tags: [roteiro]\n"));
        let sem = trocar_propriedade(PAGINA, "tags", None).unwrap();
        assert_eq!(sem, PAGINA.replace("tags:\n  - roteiro\n  - cliente\n", ""));
    }

    #[test]
    fn inclui_no_fim_do_cabecalho_e_preserva_crlf_e_bom() {
        let crlf = format!("\u{feff}{}", PAGINA.replace('\n', "\r\n"));
        let novo = trocar_propriedade(&crlf, "prazo", Some("2026-12-31")).unwrap();
        assert_eq!(novo, crlf.replace("  - cliente\r\n---", "  - cliente\r\nprazo: 2026-12-31\r\n---"));
        assert!(trocar_propriedade("# sem cabeçalho", "status", Some("x")).is_none());
        // Tirar o que não existe não muda nada.
        assert_eq!(trocar_propriedade(PAGINA, "prioridade", None).unwrap(), PAGINA);
    }

    #[test]
    fn valores_viram_yaml_seguro() {
        let t = |s: &str| valor_em_yaml("status", Some(&Valor::Texto(s.into()))).unwrap().unwrap();
        assert_eq!(t("Em andamento"), "Em andamento");
        assert_eq!(t("Média"), "Média");
        assert_eq!(t("Nota: urgente"), "\"Nota: urgente\"");
        assert_eq!(t("true"), "\"true\"");
        assert_eq!(t("42"), "\"42\"");
        assert_eq!(t("- item"), "\"- item\"");
        assert_eq!(t("  muitos   espaços \n "), "muitos espaços");
        assert_eq!(valor_em_yaml("status", Some(&Valor::Texto("  ".into()))).unwrap(), None);
        let tags = Valor::Lista(vec!["roteiro".into(), "a, b".into(), "".into(), "[x]".into()]);
        assert_eq!(valor_em_yaml("tags", Some(&tags)).unwrap().unwrap(), "[roteiro, \"a, b\", \"[x]\"]");
        assert_eq!(valor_em_yaml("tags", Some(&Valor::Lista(vec![]))).unwrap(), None);
        assert!(valor_em_yaml("prazo", Some(&Valor::Texto("31/12/2026".into()))).is_err());
        assert!(valor_em_yaml("id", Some(&Valor::Texto("X".into()))).is_err());
        assert!(valor_em_yaml("tipo", Some(&Valor::Texto("parte".into()))).is_err());
    }

    fn workspace(nome: &str) -> PathBuf {
        let r = std::env::temp_dir().join(format!("teia-teste-editar-{nome}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&r);
        std::fs::create_dir_all(r.join("projetos/video/tarefas")).unwrap();
        std::fs::write(r.join("projetos/video/_projeto.md"), "---\nid: 01P\ntipo: primaria\n---\n").unwrap();
        std::fs::write(r.join("projetos/video/tarefas/Revisar roteiro.md"), PAGINA).unwrap();
        r
    }

    /// CA-05 e CA-10: o valor novo vai para o cabeçalho; `autor`, o comentário de outra linha
    /// e o corpo continuam iguais.
    #[test]
    fn grava_propriedade_no_arquivo() {
        let r = workspace("gravar");
        let c = "projetos/video/tarefas/Revisar roteiro.md";
        gravar_propriedade(&r, c, "prazo", Some(&Valor::Texto("2026-12-31".into()))).unwrap();
        gravar_propriedade(&r, c, "prioridade", Some(&Valor::Texto("Urgente".into()))).unwrap();
        gravar_propriedade(&r, c, "status", None).unwrap();
        let texto = std::fs::read_to_string(r.join(c)).unwrap();
        let fora = gravar_propriedade(&r, "projetos/../fora.md", "status", None);
        std::fs::remove_dir_all(&r).unwrap();

        let p = interpretar_pagina(c, &texto).unwrap();
        assert_eq!(p.prazo.as_deref(), Some("2026-12-31"));
        assert_eq!(p.prioridade.as_deref(), Some("Urgente"));
        assert_eq!(p.status, None);
        assert!(texto.contains("\nautor: Ana\n") && texto.ends_with("---\n# Corpo\n\nstatus: isto é corpo\n"));
        assert!(fora.is_err());
    }

    /// CA-08: o arquivo passa a ter o novo título e o `id` continua o mesmo.
    #[test]
    fn renomeia_pelo_titulo() {
        let r = workspace("renomear");
        let c = "projetos/video/tarefas/Revisar roteiro.md";
        let novo = renomear_pagina(&r, c, "Revisar roteiro: final").unwrap();
        assert_eq!(novo, "projetos/video/tarefas/Revisar roteiro final.md");
        let texto = std::fs::read_to_string(r.join(&novo)).unwrap();
        assert!(!r.join(c).exists());
        assert_eq!(interpretar_pagina(&novo, &texto).unwrap().id, "01T");

        // Só a caixa muda: o Windows trata como o mesmo arquivo.
        let caixa = renomear_pagina(&r, &novo, "revisar roteiro final").unwrap();
        assert_eq!(caixa, "projetos/video/tarefas/revisar roteiro final.md");

        std::fs::write(r.join("projetos/video/tarefas/Outra.md"), PAGINA.replace("01T", "01O")).unwrap();
        let repetido = renomear_pagina(&r, &caixa, "Outra");
        let vazio = renomear_pagina(&r, &caixa, "  ");
        let reservado = renomear_pagina(&r, &caixa, "_projeto");
        let primaria = renomear_pagina(&r, "projetos/video/_projeto.md", "Novo nome");
        let igual = renomear_pagina(&r, &caixa, "revisar roteiro final").unwrap();
        std::fs::remove_dir_all(&r).unwrap();
        assert!(repetido.is_err() && vazio.is_err() && reservado.is_err() && primaria.is_err());
        assert_eq!(igual, caixa);
    }

    /// RF-04, CA-04 e CA-10: o cabeçalho (com `autor` e comentário) fica idêntico; só o corpo muda.
    #[test]
    fn troca_so_o_corpo() {
        let novo = trocar_corpo(PAGINA, "# Novo\n\n- item\n").unwrap();
        let fim_do_cabecalho = PAGINA.find("---\n# Corpo").unwrap() + 4;
        assert_eq!(novo, format!("{}# Novo\n\n- item\n", &PAGINA[..fim_do_cabecalho]));

        let crlf = format!("\u{feff}{}", PAGINA.replace('\n', "\r\n"));
        let novo = trocar_corpo(&crlf, "linha 1\nlinha 2\n").unwrap();
        assert!(novo.starts_with("\u{feff}---\r\nid: 01T\r\n"));
        assert!(novo.ends_with("---\r\nlinha 1\r\nlinha 2\r\n"));

        assert_eq!(trocar_corpo("---\nid: 1\ntipo: primaria\n---", "Texto").unwrap(), "---\nid: 1\ntipo: primaria\n---\nTexto");
        assert!(trocar_corpo("# sem cabeçalho", "x").is_none());
    }

    #[test]
    fn le_e_grava_o_corpo_no_arquivo() {
        let r = workspace("corpo");
        let c = "projetos/video/tarefas/Revisar roteiro.md";
        std::fs::write(r.join(c), PAGINA.replace('\n', "\r\n")).unwrap();
        assert_eq!(ler_corpo(&r, c).unwrap(), "# Corpo\n\nstatus: isto é corpo\n");
        assert!(!gravar_corpo(&r, c, "# Corpo\n\nstatus: isto é corpo\n").unwrap(), "igual: não grava");
        assert!(gravar_corpo(&r, c, "Texto novo\n").unwrap());
        let texto = std::fs::read_to_string(r.join(c)).unwrap();
        let fora = gravar_corpo(&r, "projetos/../x.md", "x");
        std::fs::remove_dir_all(&r).unwrap();
        assert!(texto.ends_with("---\r\nTexto novo\r\n"));
        assert_eq!(interpretar_pagina(c, &texto).unwrap().status.as_deref(), Some("A fazer"));
        assert!(fora.is_err());
    }
    /// `marcar-parte-tarefa` CA-01, CA-02, CA-04 e CA-05.
    #[test]
    fn tarefa_isolada_vira_parte() {
        let r = workspace("virar-parte");
        let isolada = "---\r\nid: 01G\r\ntipo: tarefa\r\npai: 01P\r\nprojeto: 01P\r\nstatus: Feito\r\nautor: Ana\r\n---\r\n# Gravar\r\n\r\ntipo: corpo\r\n";
        let c = "projetos/video/tarefas/Gravar entrevista.md";
        std::fs::write(r.join(c), isolada).unwrap();

        let novo = virar_parte(&r, c).unwrap();
        assert_eq!(novo, "projetos/video/partes/Gravar entrevista.md");
        assert!(!r.join(c).exists());
        let texto = std::fs::read_to_string(r.join(&novo)).unwrap();
        // Só a linha do tipo muda: CRLF, `autor` e o corpo continuam iguais (RN-02).
        assert_eq!(texto, isolada.replace("tipo: tarefa", "tipo: parte"));
        let p = interpretar_pagina(&novo, &texto).unwrap();
        assert_eq!((p.id.as_str(), p.tipo, p.pai.as_deref()), ("01G", TipoPagina::Parte, Some("01P")));

        // Parte não volta nem vira parte de novo (RN-01).
        let de_novo = virar_parte(&r, &novo);
        // Nome repetido em partes/: nada muda (RN-03).
        let outra = "projetos/video/tarefas/Montagem.md";
        std::fs::write(r.join(outra), isolada.replace("01G", "01M")).unwrap();
        std::fs::write(r.join("projetos/video/partes/Montagem.md"), "---\nid: 01X\ntipo: parte\npai: 01P\nprojeto: 01P\n---\n").unwrap();
        let repetida = virar_parte(&r, outra);
        let ficou = std::fs::read_to_string(r.join(outra)).unwrap();
        // Tarefa de uma parte vira subparte, com o mesmo pai (AD-054).
        let de_parte = "projetos/video/tarefas/Cortar cenas.md";
        std::fs::write(r.join(de_parte), isolada.replace("01G", "01C").replace("pai: 01P", "pai: 01G")).unwrap();
        let sub = virar_parte(&r, de_parte).unwrap();
        let texto_sub = std::fs::read_to_string(r.join(&sub)).unwrap();
        // Pai que não é parte nem primária (outra tarefa): recusa.
        let de_tarefa = "projetos/video/tarefas/Detalhe.md";
        std::fs::write(r.join(de_tarefa), isolada.replace("01G", "01D").replace("pai: 01P", "pai: 01M")).unwrap();
        let pai_tarefa = virar_parte(&r, de_tarefa);
        // Tarefa sem `pai` não vira parte.
        let sem_pai = virar_parte(&r, "projetos/video/tarefas/Revisar roteiro.md");
        let primaria = virar_parte(&r, "projetos/video/_projeto.md");
        std::fs::remove_dir_all(&r).unwrap();
        assert!(de_novo.is_err());
        assert!(repetida.unwrap_err().contains("Já existe uma parte"));
        assert_eq!(ficou, isolada.replace("01G", "01M"));
        assert!(sem_pai.is_err() && primaria.is_err());
        assert_eq!(sub, "projetos/video/partes/Cortar cenas.md");
        let p_sub = interpretar_pagina(&sub, &texto_sub).unwrap();
        assert_eq!((p_sub.tipo, p_sub.pai.as_deref()), (TipoPagina::Parte, Some("01G")));
        assert!(pai_tarefa.is_err());
    }

    /// `kanban-da-parte` CA-09 (AD-051): `colunas` grava como lista, só em partes; lista vazia volta ao padrão.
    #[test]
    fn colunas_da_parte_gravam_como_lista() {
        let r = workspace("colunas");
        std::fs::create_dir_all(r.join("projetos/video/partes")).unwrap();
        let c = "projetos/video/partes/Montagem.md";
        std::fs::write(r.join(c), "---\nid: 01M\ntipo: parte\npai: 01P\nprojeto: 01P\n---\nCorpo\n").unwrap();
        let lista = |v: &[&str]| Valor::Lista(v.iter().map(|s| s.to_string()).collect());

        gravar_propriedade(&r, c, "colunas", Some(&lista(&["A fazer", "Feito", "Nota: x"]))).unwrap();
        let texto = std::fs::read_to_string(r.join(c)).unwrap();
        let p = interpretar_pagina(c, &texto).unwrap();
        gravar_propriedade(&r, c, "colunas", Some(&lista(&[]))).unwrap();
        let padrao = std::fs::read_to_string(r.join(c)).unwrap();
        let em_tarefa = gravar_propriedade(&r, "projetos/video/tarefas/Revisar roteiro.md", "colunas", Some(&lista(&["A fazer"])));
        let texto_solto = gravar_propriedade(&r, c, "colunas", Some(&Valor::Texto("A fazer".into())));
        std::fs::remove_dir_all(&r).unwrap();

        assert_eq!(p.colunas, Some(vec!["A fazer".to_string(), "Feito".to_string(), "Nota: x".to_string()]));
        assert!(texto.ends_with("---\nCorpo\n"));
        assert_eq!(padrao, "---\nid: 01M\ntipo: parte\npai: 01P\nprojeto: 01P\n---\nCorpo\n");
        assert!(em_tarefa.is_err() && texto_solto.is_err());
    }
}
