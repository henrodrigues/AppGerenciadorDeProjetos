//! Listas de valores de `status` e `prioridade` (AD-010, AD-039, AD-045), guardadas em
//! `.app/listas.yaml`, editável à mão. Valor usado numa página e ausente da lista entra na
//! lista; se o arquivo sumir, é recriado com o padrão mais os valores das páginas.

use crate::workspace::{Aviso, Pagina, TipoAviso};
use serde::{Deserialize, Serialize};
use std::path::Path;

pub const ARQUIVO: &str = ".app/listas.yaml";

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Listas {
    #[serde(default)]
    pub status: Vec<String>,
    #[serde(default)]
    pub prioridade: Vec<String>,
}

impl Default for Listas {
    /// Valores padrão (AD-045).
    fn default() -> Self {
        let lista = |v: &[&str]| v.iter().map(|s| s.to_string()).collect();
        Listas {
            status: lista(&["A fazer", "Em andamento", "Feito"]),
            prioridade: lista(&["Alta", "Média", "Baixa"]),
        }
    }
}

/// Lê as listas, inclui os valores usados nas páginas que faltam (AD-039) e grava o arquivo
/// se algo mudou. Arquivo ilegível não é sobrescrito: vira aviso e valem o padrão e as páginas.
pub fn sincronizar(raiz: &Path, paginas: &[Pagina]) -> (Listas, Option<Aviso>) {
    let arquivo = raiz.join(ARQUIVO);
    let (mut listas, existe, mut aviso) = match std::fs::read_to_string(&arquivo) {
        Ok(texto) => match serde_yaml::from_str::<Listas>(&texto) {
            Ok(l) => (l, true, None),
            Err(e) => (Listas::default(), true, Some(problema(format!("listas de valores ilegíveis; usando o padrão: {e}")))),
        },
        Err(_) => (Listas::default(), false, None),
    };
    let mut mudou = !existe;
    for p in paginas {
        mudou |= incluir(&mut listas.status, p.status.as_deref());
        mudou |= incluir(&mut listas.prioridade, p.prioridade.as_deref());
    }
    if mudou && aviso.is_none() {
        if let Err(e) = gravar(raiz, &listas) {
            aviso = Some(problema(format!("não foi possível gravar as listas de valores: {e}")));
        }
    }
    (listas, aviso)
}

/// Inclui um valor novo numa lista, escolhido pelo usuário no editor (AD-010).
pub fn incluir_valor(raiz: &Path, campo: &str, valor: &str) -> Result<Listas, String> {
    let (mut listas, aviso) = sincronizar(raiz, &[]);
    if let Some(a) = aviso {
        return Err(a.mensagem);
    }
    let lista = match campo {
        "status" => &mut listas.status,
        "prioridade" => &mut listas.prioridade,
        _ => return Err(format!("campo sem lista de valores: {campo}")),
    };
    if incluir(lista, Some(valor)) {
        gravar(raiz, &listas)?;
    }
    Ok(listas)
}

/// Acrescenta no fim, sem repetir (comparação exata, como no arquivo).
fn incluir(lista: &mut Vec<String>, valor: Option<&str>) -> bool {
    match valor.map(str::trim) {
        Some(v) if !v.is_empty() && !lista.iter().any(|x| x == v) => {
            lista.push(v.to_string());
            true
        }
        _ => false,
    }
}

fn gravar(raiz: &Path, listas: &Listas) -> Result<(), String> {
    std::fs::create_dir_all(raiz.join(".app")).map_err(|e| e.to_string())?;
    let texto = format!(
        "# Listas de valores do Teia (AD-045). Pode editar: a ordem daqui é a ordem no app.\n{}",
        serde_yaml::to_string(listas).map_err(|e| e.to_string())?
    );
    std::fs::write(raiz.join(ARQUIVO), texto).map_err(|e| e.to_string())
}

fn problema(mensagem: String) -> Aviso {
    Aviso { caminho: ARQUIVO.to_string(), mensagem, tipo: TipoAviso::Problema, conversao: None }
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::workspace::interpretar_pagina;

    fn raiz(nome: &str) -> std::path::PathBuf {
        let r = std::env::temp_dir().join(format!("teia-teste-listas-{nome}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&r);
        std::fs::create_dir_all(&r).unwrap();
        r
    }

    fn tarefa(status: &str, prioridade: &str) -> Pagina {
        let texto = format!("---\nid: 01T\ntipo: tarefa\nprojeto: 01P\nstatus: {status}\nprioridade: {prioridade}\n---\n");
        interpretar_pagina("projetos/a/tarefas/t.md", &texto).unwrap()
    }

    #[test]
    fn sem_arquivo_cria_com_o_padrao() {
        let r = raiz("padrao");
        let (listas, aviso) = sincronizar(&r, &[]);
        let gravado = std::fs::read_to_string(r.join(ARQUIVO)).unwrap();
        std::fs::remove_dir_all(&r).unwrap();
        assert!(aviso.is_none());
        assert_eq!(listas, Listas::default());
        assert_eq!(serde_yaml::from_str::<Listas>(&gravado).unwrap(), Listas::default());
    }

    /// `leitura-de-paginas` CA-12: valor fora da lista, vindo de fora do app, entra na lista.
    #[test]
    fn valor_das_paginas_entra_na_lista() {
        let r = raiz("paginas");
        let (listas, _) = sincronizar(&r, &[tarefa("Revisão", "Urgente"), tarefa("Feito", "Alta")]);
        let (de_novo, _) = sincronizar(&r, &[]);
        std::fs::remove_dir_all(&r).unwrap();
        assert_eq!(listas.status, ["A fazer", "Em andamento", "Feito", "Revisão"]);
        assert_eq!(listas.prioridade, ["Alta", "Média", "Baixa", "Urgente"]);
        assert_eq!(de_novo, listas, "a lista gravada guarda o valor novo");
    }

    #[test]
    fn respeita_a_ordem_e_os_valores_do_usuario() {
        let r = raiz("usuario");
        std::fs::create_dir_all(r.join(".app")).unwrap();
        std::fs::write(r.join(ARQUIVO), "status: [Ideia, Fazendo, Pronto]\nprioridade: [P1, P2]\n").unwrap();
        let (listas, aviso) = sincronizar(&r, &[]);
        let gravado = std::fs::read_to_string(r.join(ARQUIVO)).unwrap();
        std::fs::remove_dir_all(&r).unwrap();
        assert!(aviso.is_none());
        assert_eq!(listas.status, ["Ideia", "Fazendo", "Pronto"]);
        assert_eq!(gravado, "status: [Ideia, Fazendo, Pronto]\nprioridade: [P1, P2]\n", "nada mudou, nada gravado");
    }

    #[test]
    fn arquivo_ilegivel_vira_aviso_e_nao_e_sobrescrito() {
        let r = raiz("ilegivel");
        std::fs::create_dir_all(r.join(".app")).unwrap();
        std::fs::write(r.join(ARQUIVO), "status: [aberto\n").unwrap();
        let (listas, aviso) = sincronizar(&r, &[tarefa("Revisão", "Alta")]);
        let gravado = std::fs::read_to_string(r.join(ARQUIVO)).unwrap();
        std::fs::remove_dir_all(&r).unwrap();
        assert_eq!(aviso.unwrap().tipo, TipoAviso::Problema);
        assert!(listas.status.contains(&"Revisão".to_string()));
        assert_eq!(gravado, "status: [aberto\n");
    }

    /// `editor-de-pagina` CA-06: valor digitado no editor entra na lista.
    #[test]
    fn inclui_valor_escolhido_no_editor() {
        let r = raiz("incluir");
        let listas = incluir_valor(&r, "prioridade", "Urgente").unwrap();
        let repetido = incluir_valor(&r, "prioridade", "Urgente").unwrap();
        let invalido = incluir_valor(&r, "prazo", "2026-12-31");
        std::fs::remove_dir_all(&r).unwrap();
        assert_eq!(listas.prioridade, ["Alta", "Média", "Baixa", "Urgente"]);
        assert_eq!(repetido, listas);
        assert!(invalido.is_err());
    }
}
