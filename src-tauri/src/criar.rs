//! Criar projeto (`criar-projeto` RF-03 a RF-05): pasta do projeto em `projetos/`, com a
//! página primária `_projeto.md` e as subpastas `partes/` e `tarefas/`.

use crate::workspace::{TipoPagina, interpretar_pagina};
use std::path::Path;

/// Propriedades que o painel "Criar novo" oferece como colunas da base, na ordem em que
/// aparecem (AD-043).
pub const PROPRIEDADES_DA_BASE: [&str; 5] = ["status", "prioridade", "prazo", "tags", "criado"];

/// Caracteres que o Windows não aceita em nomes de arquivo e pasta (AD-033).
const PROIBIDOS: [char; 9] = ['\\', '/', ':', '*', '?', '"', '<', '>', '|'];

/// Nomes que o Windows reserva para dispositivos, mesmo com extensão.
const RESERVADOS: [&str; 22] = [
    "CON", "PRN", "AUX", "NUL", "COM1", "COM2", "COM3", "COM4", "COM5", "COM6", "COM7", "COM8", "COM9", "LPT1",
    "LPT2", "LPT3", "LPT4", "LPT5", "LPT6", "LPT7", "LPT8", "LPT9",
];

/// Regra do nome de pastas e arquivos (AD-033): o nome exato, sem os caracteres proibidos no Windows. Espaços
/// repetidos viram um só, e o Windows não aceita ponto nem espaço no fim.
/// Regra isolada aqui de propósito: as decisões podem mudar nos testes (AD-032).
pub fn nome_valido(nome: &str) -> Result<String, String> {
    let limpo: String = nome.chars().filter(|c| !PROIBIDOS.contains(c) && !c.is_control()).collect();
    let limpo = limpo.split_whitespace().collect::<Vec<_>>().join(" ");
    let limpo = limpo.trim_end_matches(['.', ' ']).to_string();
    if limpo.is_empty() {
        return Err(if nome.trim().is_empty() {
            "Dê um nome.".to_string()
        } else {
            "O nome só tem caracteres que o Windows não aceita em nomes de arquivo.".to_string()
        });
    }
    let base = limpo.split('.').next().unwrap_or("").trim().to_uppercase();
    if RESERVADOS.contains(&base.as_str()) {
        return Err(format!("\"{limpo}\" é um nome reservado do Windows; escolha outro."));
    }
    Ok(limpo)
}

/// Cria o projeto e devolve o caminho de `_projeto.md`, relativo à raiz. `criado` é a data
/// de hoje (`AAAA-MM-DD`), informada pela interface, que conhece o fuso do usuário.
/// Se algo falhar no meio, a pasta nova é apagada: ou o projeto nasce inteiro, ou nada muda.
pub fn criar_projeto(raiz: &Path, nome: &str, propriedades: &[String], criado: &str) -> Result<String, String> {
    let pasta = nome_valido(nome)?;
    let projetos = raiz.join("projetos");
    if !projetos.is_dir() {
        return Err("A pasta projetos não existe neste workspace.".into());
    }
    if !data_valida(criado) {
        return Err(format!("data de criação inválida: {criado}"));
    }
    if let Some(p) = propriedades.iter().find(|p| !PROPRIEDADES_DA_BASE.contains(&p.as_str())) {
        return Err(format!("propriedade desconhecida: {p}"));
    }
    let escolhidas: Vec<&str> =
        PROPRIEDADES_DA_BASE.into_iter().filter(|p| propriedades.iter().any(|e| e == p)).collect();

    // Nome repetido ganha sufixo -2, -3… (AD-014).
    let mut nome_final = pasta.clone();
    let mut n = 2;
    while projetos.join(&nome_final).exists() {
        nome_final = format!("{pasta}-{n}");
        n += 1;
    }
    let dir = projetos.join(&nome_final);
    std::fs::create_dir(&dir).map_err(|e| format!("não foi possível criar a pasta do projeto: {e}"))?;

    let id = ulid::Ulid::new().to_string();
    let texto = format!(
        "---\nid: {id}\ntipo: primaria\ncriado: {criado}\npropriedades: [{}]\n---\n",
        escolhidas.join(", ")
    );
    let resultado = std::fs::create_dir(dir.join("partes"))
        .and_then(|_| std::fs::create_dir(dir.join("tarefas")))
        .and_then(|_| std::fs::write(dir.join("_projeto.md"), texto));
    if let Err(e) = resultado {
        let _ = std::fs::remove_dir_all(&dir);
        return Err(format!("não foi possível criar o projeto: {e}"));
    }
    Ok(format!("projetos/{nome_final}/_projeto.md"))
}

/// Título das linhas novas; o usuário troca na própria célula (AD-025).
pub const TITULO_NOVO: &str = "Sem título";

/// Cria uma tarefa isolada ou uma parte ligada à página primária, pelo botão de nova linha da
/// base de dados (`base-de-dados` RF-07, AD-037, AD-046). `primaria` é o caminho do
/// `_projeto.md`; `tipo` é `"tarefa"` ou `"parte"`. Devolve o caminho da página nova.
/// Título repetido ganha número ("Sem título 2"); nenhum arquivo é sobrescrito.
pub fn criar_pagina(raiz: &Path, primaria: &str, tipo: &str, criado: &str) -> Result<String, String> {
    let pasta_tipo = match tipo {
        "tarefa" => "tarefas",
        "parte" => "partes",
        _ => return Err(format!("tipo inválido para nova linha: {tipo}")),
    };
    if !data_valida(criado) {
        return Err(format!("data de criação inválida: {criado}"));
    }
    let partes: Vec<&str> = primaria.split('/').collect();
    let valido = partes.len() == 3
        && partes[0] == "projetos"
        && partes[2] == "_projeto.md"
        && !partes[1].is_empty()
        && partes[1] != ".."
        && partes[1] != ".";
    let arquivo_primaria = raiz.join(primaria);
    if !valido || !arquivo_primaria.is_file() {
        return Err(format!("página do projeto não encontrada: {primaria}"));
    }
    let texto = std::fs::read_to_string(&arquivo_primaria).map_err(|e| format!("não foi possível ler: {e}"))?;
    let pagina = interpretar_pagina(primaria, &texto)?;
    if pagina.tipo != TipoPagina::Primaria {
        return Err("a página do projeto não é uma página primária".into());
    }
    let projeto = partes[1];
    let dir = raiz.join("projetos").join(projeto).join(pasta_tipo);
    std::fs::create_dir_all(&dir).map_err(|e| format!("não foi possível criar a pasta {pasta_tipo}: {e}"))?;

    let id = ulid::Ulid::new().to_string();
    let conteudo = format!("---\nid: {id}\ntipo: {tipo}\npai: {pai}\nprojeto: {pai}\ncriado: {criado}\n---\n", pai = pagina.id);
    criar_sem_titulo(&dir, &format!("projetos/{projeto}/{pasta_tipo}"), &conteudo)
}

/// Grava a página nova como "Sem título.md", ou "Sem título 2.md" e assim por diante, sem
/// sobrescrever nada. `rel` é a pasta relativa à raiz; devolve o caminho da página.
fn criar_sem_titulo(dir: &Path, rel: &str, conteudo: &str) -> Result<String, String> {
    let mut n = 1;
    loop {
        let titulo = if n == 1 { TITULO_NOVO.to_string() } else { format!("{TITULO_NOVO} {n}") };
        let nome = format!("{titulo}.md");
        match std::fs::OpenOptions::new().write(true).create_new(true).open(dir.join(&nome)) {
            Ok(mut f) => {
                use std::io::Write;
                if let Err(e) = f.write_all(conteudo.as_bytes()) {
                    drop(f);
                    let _ = std::fs::remove_file(dir.join(&nome));
                    return Err(format!("não foi possível criar a página: {e}"));
                }
                return Ok(format!("{rel}/{nome}"));
            }
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => n += 1,
            Err(e) => return Err(format!("não foi possível criar a página: {e}")),
        }
    }
}

/// Nova tarefa pelo Kanban (`kanban-da-parte` RF-07, AD-029): fica em `tarefas/` do projeto,
/// com `pai` = a parte, `projeto` = o projeto da parte e o `status` da coluna, se houver.
pub fn criar_tarefa_da_parte(raiz: &Path, parte: &str, status: Option<&str>, criado: &str) -> Result<String, String> {
    if !data_valida(criado) {
        return Err(format!("data de criação inválida: {criado}"));
    }
    let arquivo = crate::editar::arquivo_da_pagina(raiz, parte)?;
    let texto = std::fs::read_to_string(&arquivo).map_err(|e| format!("não foi possível ler: {e}"))?;
    let pagina = interpretar_pagina(parte, &texto)?;
    if pagina.tipo != TipoPagina::Parte {
        return Err("as tarefas do Kanban só nascem dentro de uma parte".into());
    }
    let projeto = parte.split('/').nth(1).ok_or("caminho inválido")?;
    let linha_status = match status {
        Some(s) => crate::editar::valor_em_yaml("status", Some(&crate::editar::Valor::Texto(s.to_string())))?
            .map(|v| format!("status: {v}\n"))
            .unwrap_or_default(),
        None => String::new(),
    };
    let dir = raiz.join("projetos").join(projeto).join("tarefas");
    std::fs::create_dir_all(&dir).map_err(|e| format!("não foi possível criar a pasta tarefas: {e}"))?;
    let id = ulid::Ulid::new().to_string();
    let conteudo = format!(
        "---\nid: {id}\ntipo: tarefa\npai: {pai}\nprojeto: {proj}\ncriado: {criado}\n{linha_status}---\n",
        pai = pagina.id,
        proj = pagina.projeto
    );
    criar_sem_titulo(&dir, &format!("projetos/{projeto}/tarefas"), &conteudo)
}

pub(crate) fn data_valida(data: &str) -> bool {
    let b = data.as_bytes();
    b.len() == 10
        && b.iter().enumerate().all(|(i, c)| if i == 4 || i == 7 { *c == b'-' } else { c.is_ascii_digit() })
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::workspace::ler_workspace;

    fn workspace_vazio(nome: &str) -> std::path::PathBuf {
        let raiz = std::env::temp_dir().join(format!("teia-teste-criar-{nome}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&raiz);
        std::fs::create_dir_all(raiz.join("projetos")).unwrap();
        raiz
    }

    fn padrao() -> Vec<String> {
        ["status", "prioridade", "prazo", "tags"].map(String::from).to_vec()
    }

    /// CA-03, CA-04, CA-05 e CA-13.
    #[test]
    fn cria_pasta_primaria_e_subpastas() {
        let raiz = workspace_vazio("cria");
        let caminho = criar_projeto(&raiz, "Vídeo institucional", &padrao(), "2026-12-23").unwrap();
        assert_eq!(caminho, "projetos/Vídeo institucional/_projeto.md");

        let dir = raiz.join("projetos/Vídeo institucional");
        assert!(dir.join("partes").is_dir() && dir.join("tarefas").is_dir());
        let texto = std::fs::read_to_string(dir.join("_projeto.md")).unwrap();
        assert!(texto.contains("\ntipo: primaria\n"));
        assert!(texto.contains("\ncriado: 2026-12-23\n"));
        assert!(texto.contains("\npropriedades: [status, prioridade, prazo, tags]\n"));
        assert!(!texto.contains("pai:") && !texto.contains("projeto:"));

        let ws = ler_workspace(&raiz).unwrap();
        std::fs::remove_dir_all(&raiz).unwrap();
        assert!(ws.avisos.is_empty(), "{:?}", ws.avisos.first());
        let p = &ws.paginas[0];
        assert_eq!((p.titulo.as_str(), p.tipo), ("Vídeo institucional", TipoPagina::Primaria));
        assert_eq!(p.projeto, p.id);
        assert_eq!(p.criado.as_deref(), Some("2026-12-23"));
        assert_eq!(p.propriedades.as_deref(), Some(&padrao()[..]));
    }

    /// CA-13: só as propriedades marcadas, sempre na ordem do painel.
    #[test]
    fn grava_so_as_propriedades_marcadas() {
        let raiz = workspace_vazio("propriedades");
        let marcadas = ["prazo", "status"].map(String::from);
        criar_projeto(&raiz, "A", &marcadas, "2026-12-23").unwrap();
        criar_projeto(&raiz, "B", &[], "2026-12-23").unwrap();
        let a = std::fs::read_to_string(raiz.join("projetos/A/_projeto.md")).unwrap();
        let b = std::fs::read_to_string(raiz.join("projetos/B/_projeto.md")).unwrap();
        let invalida = criar_projeto(&raiz, "C", &["id".to_string()], "2026-12-23");
        let ws = ler_workspace(&raiz).unwrap();
        std::fs::remove_dir_all(&raiz).unwrap();

        assert!(a.contains("\npropriedades: [status, prazo]\n"));
        assert!(b.contains("\npropriedades: []\n"));
        assert!(invalida.is_err());
        assert_eq!(ws.paginas.len(), 2);
    }

    /// CA-06 e CA-09: nome repetido ganha sufixo, e cada projeto tem `id` próprio.
    #[test]
    fn nome_repetido_ganha_sufixo() {
        let raiz = workspace_vazio("repetido");
        let um = criar_projeto(&raiz, "Vídeo institucional", &padrao(), "2026-12-23").unwrap();
        let dois = criar_projeto(&raiz, "Vídeo institucional", &padrao(), "2026-12-23").unwrap();
        let tres = criar_projeto(&raiz, "vídeo institucional", &padrao(), "2026-12-23").unwrap();
        let ws = ler_workspace(&raiz).unwrap();
        std::fs::remove_dir_all(&raiz).unwrap();

        assert_eq!(um, "projetos/Vídeo institucional/_projeto.md");
        assert_eq!(dois, "projetos/Vídeo institucional-2/_projeto.md");
        // O Windows não diferencia maiúsculas de minúsculas nos nomes de pasta.
        if cfg!(windows) {
            assert_eq!(tres, "projetos/vídeo institucional-3/_projeto.md");
        }
        assert_eq!(ws.paginas.len(), 3);
        assert!(ws.avisos.is_empty(), "ids repetidos: {:?}", ws.avisos.first());
    }

    /// CA-12 e CA-10: caracteres proibidos saem; nome vazio não cria nada.
    #[test]
    fn regra_do_nome() {
        assert_eq!(nome_valido("Roteiro: versão 2").unwrap(), "Roteiro versão 2");
        assert_eq!(nome_valido("  a/b\\c*d?e\"f<g>h|i  ").unwrap(), "abcdefghi");
        assert_eq!(nome_valido("Fim com ponto...").unwrap(), "Fim com ponto");
        assert_eq!(nome_valido("Versão 1.2").unwrap(), "Versão 1.2");
        assert!(nome_valido("").is_err());
        assert!(nome_valido("   ").is_err());
        assert!(nome_valido("???").is_err());
        assert!(nome_valido("con").is_err());
        assert!(nome_valido("LPT1.txt").is_err());
        assert_eq!(nome_valido("Console").unwrap(), "Console");

        let raiz = workspace_vazio("vazio");
        assert!(criar_projeto(&raiz, "  ", &padrao(), "2026-12-23").is_err());
        let vazia = std::fs::read_dir(raiz.join("projetos")).unwrap().next().is_none();
        std::fs::remove_dir_all(&raiz).unwrap();
        assert!(vazia);
    }

    /// CA-08: sem `projetos/`, nada é criado; a interface pergunta antes de preparar a pasta.
    #[test]
    fn sem_pasta_projetos_nao_cria_nada() {
        let raiz = workspace_vazio("sem-projetos");
        std::fs::remove_dir(raiz.join("projetos")).unwrap();
        let resultado = criar_projeto(&raiz, "Vídeo", &padrao(), "2026-12-23");
        let vazia = std::fs::read_dir(&raiz).unwrap().next().is_none();
        std::fs::remove_dir_all(&raiz).unwrap();
        assert!(resultado.is_err());
        assert!(vazia);
    }

    #[test]
    fn data_precisa_ser_aaaa_mm_dd() {
        assert!(data_valida("2026-12-23"));
        assert!(!data_valida("23/12/2026"));
        assert!(!data_valida("2026-1-2"));
        assert!(!data_valida("2026-12-23\nid: x"));
    }

    /// base-de-dados CA-07 e CA-14: nova linha nasce em tarefas/ ou partes/, ligada à primária.
    #[test]
    fn nova_linha_cria_tarefa_ou_parte_ligada_a_primaria() {
        let raiz = workspace_vazio("nova-linha");
        let primaria = criar_projeto(&raiz, "Projeto", &padrao(), "2026-12-25").unwrap();
        let t1 = criar_pagina(&raiz, &primaria, "tarefa", "2026-12-25").unwrap();
        let t2 = criar_pagina(&raiz, &primaria, "tarefa", "2026-12-25").unwrap();
        let p1 = criar_pagina(&raiz, &primaria, "parte", "2026-12-25").unwrap();
        let tipo_errado = criar_pagina(&raiz, &primaria, "primaria", "2026-12-25");
        let fora = criar_pagina(&raiz, "projetos/../_projeto.md", "tarefa", "2026-12-25");
        let ws = ler_workspace(&raiz).unwrap();
        std::fs::remove_dir_all(&raiz).unwrap();

        assert_eq!(t1, "projetos/Projeto/tarefas/Sem título.md");
        assert_eq!(t2, "projetos/Projeto/tarefas/Sem título 2.md", "não sobrescreve");
        assert_eq!(p1, "projetos/Projeto/partes/Sem título.md");
        assert!(tipo_errado.is_err() && fora.is_err());
        assert!(ws.avisos.is_empty(), "{:?}", ws.avisos.first());
        let prim = ws.paginas.iter().find(|p| p.tipo == TipoPagina::Primaria).unwrap();
        let tarefa = ws.paginas.iter().find(|p| p.caminho == t1).unwrap();
        let parte = ws.paginas.iter().find(|p| p.caminho == p1).unwrap();
        assert_eq!(tarefa.tipo, TipoPagina::Tarefa);
        assert_eq!(parte.tipo, TipoPagina::Parte);
        for p in [tarefa, parte] {
            assert_eq!(p.pai.as_deref(), Some(prim.id.as_str()));
            assert_eq!(p.projeto, prim.id);
            assert_eq!(p.criado.as_deref(), Some("2026-12-25"));
            assert_eq!(p.titulo.starts_with("Sem título"), true);
        }
    }

    /// `kanban-da-parte` CA-07: a tarefa nasce em tarefas/, ligada à parte, com o status da coluna.
    #[test]
    fn nova_tarefa_do_kanban_fica_na_parte() {
        let raiz = workspace_vazio("tarefa-da-parte");
        let primaria = criar_projeto(&raiz, "Projeto", &padrao(), "2026-12-25").unwrap();
        let parte = criar_pagina(&raiz, &primaria, "parte", "2026-12-25").unwrap();
        let t1 = criar_tarefa_da_parte(&raiz, &parte, Some("A fazer"), "2026-12-25").unwrap();
        let t2 = criar_tarefa_da_parte(&raiz, &parte, Some("Nota: urgente"), "2026-12-25").unwrap();
        let t3 = criar_tarefa_da_parte(&raiz, &parte, None, "2026-12-25").unwrap();
        let em_tarefa = criar_tarefa_da_parte(&raiz, &t1, None, "2026-12-25");
        let na_primaria = criar_tarefa_da_parte(&raiz, &primaria, None, "2026-12-25");
        let ws = ler_workspace(&raiz).unwrap();
        std::fs::remove_dir_all(&raiz).unwrap();

        assert_eq!(t1, "projetos/Projeto/tarefas/Sem título.md");
        assert_eq!(t2, "projetos/Projeto/tarefas/Sem título 2.md");
        assert!(em_tarefa.is_err() && na_primaria.is_err());
        assert!(ws.avisos.is_empty(), "{:?}", ws.avisos.first());
        let id_parte = &ws.paginas.iter().find(|p| p.caminho == parte).unwrap().id;
        let prim = &ws.paginas.iter().find(|p| p.tipo == TipoPagina::Primaria).unwrap().id;
        let achar = |c: &str| ws.paginas.iter().find(|p| p.caminho == c).unwrap();
        for c in [&t1, &t2, &t3] {
            let p = achar(c);
            assert_eq!(p.tipo, TipoPagina::Tarefa);
            assert_eq!(p.pai.as_ref(), Some(id_parte));
            assert_eq!(&p.projeto, prim);
        }
        assert_eq!(achar(&t1).status.as_deref(), Some("A fazer"));
        assert_eq!(achar(&t2).status.as_deref(), Some("Nota: urgente"));
        assert_eq!(achar(&t3).status, None);
    }
}
