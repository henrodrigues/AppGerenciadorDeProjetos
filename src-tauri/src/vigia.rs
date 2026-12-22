//! Vigia de arquivos (`mudancas-externas` RF-01, RF-04): avisa quando algo muda em `projetos/`
//! fora do app. Quem recebe o aviso relê o workspace inteiro, que leva menos de 1 s com
//! 5.000 páginas (medição da fase 1, PR #14).

use notify::event::ModifyKind;
use notify::{Event, EventKind, RecommendedWatcher, RecursiveMode, Watcher};
use std::path::Path;
use std::sync::mpsc::{self, RecvTimeoutError};
use std::time::Duration;

/// Tempo sem mudanças antes de avisar. Junta numa só releitura as rajadas de eventos de um
/// salvamento, de um `git checkout` ou de uma pasta copiada.
pub const ESPERA: Duration = Duration::from_millis(300);

/// Vigia ativa. Ao ser descartada, para de vigiar e encerra a sua thread.
pub struct Vigia {
    _observador: RecommendedWatcher,
}

/// Começa a vigiar `raiz/projetos` e chama `ao_mudar` depois de cada rajada de mudanças.
pub fn vigiar(raiz: &Path, ao_mudar: impl Fn() + Send + 'static) -> Result<Vigia, String> {
    let (tx, rx) = mpsc::channel::<()>();
    let mut observador = notify::recommended_watcher(move |res: notify::Result<Event>| {
        if res.is_ok_and(|ev| importa(&ev)) {
            let _ = tx.send(());
        }
    })
    .map_err(|e| format!("não foi possível vigiar a pasta: {e}"))?;
    observador
        .watch(&raiz.join("projetos"), RecursiveMode::Recursive)
        .map_err(|e| format!("não foi possível vigiar a pasta: {e}"))?;

    std::thread::spawn(move || {
        // Quando o observador é descartado, o canal fecha e a thread termina.
        while rx.recv().is_ok() {
            loop {
                match rx.recv_timeout(ESPERA) {
                    Ok(()) => continue,
                    Err(RecvTimeoutError::Timeout) => break,
                    Err(RecvTimeoutError::Disconnected) => return,
                }
            }
            ao_mudar();
        }
    });
    Ok(Vigia { _observador: observador })
}

/// Só interessam mudanças em arquivos `.md` e pastas criadas, renomeadas ou apagadas.
/// Leituras não contam, para a própria releitura do app não gerar outro aviso. A simples
/// "modificação" de uma pasta também não conta: o Windows a informa sempre que um arquivo
/// dentro dela muda, inclusive quando é uma foto.
fn importa(ev: &Event) -> bool {
    let e_pagina = |p: &std::path::PathBuf| p.extension().is_some_and(|e| e.eq_ignore_ascii_case("md"));
    match ev.kind {
        EventKind::Access(_) => false,
        // O caminho apagado já não existe, então não dá para saber se era pasta.
        EventKind::Remove(_) => true,
        EventKind::Create(_) | EventKind::Modify(ModifyKind::Name(_)) => {
            ev.paths.iter().any(|p| e_pagina(p) || p.is_dir())
        }
        _ => ev.paths.iter().any(e_pagina),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::mpsc::Receiver;

    fn pasta_vigiada(nome: &str) -> std::path::PathBuf {
        let raiz = std::env::temp_dir().join(format!("teia-teste-vigia-{nome}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&raiz);
        std::fs::create_dir_all(raiz.join("projetos/video/tarefas")).unwrap();
        raiz
    }

    fn vigiar_com_canal(raiz: &Path) -> (Vigia, Receiver<()>) {
        let (tx, rx) = mpsc::channel();
        let vigia = vigiar(raiz, move || {
            let _ = tx.send(());
        })
        .unwrap();
        (vigia, rx)
    }

    #[test]
    fn avisa_quando_uma_pagina_muda() {
        let raiz = pasta_vigiada("muda");
        let (vigia, rx) = vigiar_com_canal(&raiz);

        std::fs::write(raiz.join("projetos/video/tarefas/Nova.md"), "---\nid: 01T\ntipo: tarefa\n---\n").unwrap();
        assert!(rx.recv_timeout(Duration::from_secs(2)).is_ok(), "criar não gerou aviso");

        std::fs::remove_file(raiz.join("projetos/video/tarefas/Nova.md")).unwrap();
        assert!(rx.recv_timeout(Duration::from_secs(2)).is_ok(), "apagar não gerou aviso");

        drop(vigia);
        std::fs::remove_dir_all(&raiz).unwrap();
    }

    #[test]
    fn rajada_vira_um_aviso_so() {
        let raiz = pasta_vigiada("rajada");
        let (vigia, rx) = vigiar_com_canal(&raiz);

        for k in 0..20 {
            std::fs::write(raiz.join(format!("projetos/video/tarefas/T{k}.md")), "x").unwrap();
        }
        assert!(rx.recv_timeout(Duration::from_secs(2)).is_ok(), "a rajada não gerou aviso");
        // Pode sobrar no máximo um aviso de eventos atrasados; nunca um por arquivo.
        std::thread::sleep(ESPERA * 3);
        assert!(rx.try_iter().count() <= 1);

        drop(vigia);
        std::fs::remove_dir_all(&raiz).unwrap();
    }

    #[test]
    fn ignora_arquivos_que_nao_sao_paginas() {
        let raiz = pasta_vigiada("ignora");
        let (vigia, rx) = vigiar_com_canal(&raiz);

        std::fs::write(raiz.join("projetos/video/tarefas/foto.jpg"), "x").unwrap();
        assert!(rx.recv_timeout(ESPERA * 4).is_err(), "arquivo .jpg gerou aviso");

        drop(vigia);
        std::fs::remove_dir_all(&raiz).unwrap();
    }

    #[test]
    fn escolhe_os_eventos_que_importam() {
        use notify::event::{AccessKind, CreateKind, DataChange, RemoveKind, RenameMode};
        let pasta = std::env::temp_dir();
        let ev = |kind, caminho: &Path| Event::new(kind).add_path(caminho.to_path_buf());

        assert!(importa(&ev(EventKind::Modify(ModifyKind::Data(DataChange::Any)), Path::new("a/T.md"))));
        assert!(importa(&ev(EventKind::Modify(ModifyKind::Any), Path::new("a/T.MD"))));
        assert!(importa(&ev(EventKind::Remove(RemoveKind::Any), Path::new("a/pasta"))));
        assert!(importa(&ev(EventKind::Create(CreateKind::Any), &pasta)));
        assert!(importa(&ev(EventKind::Modify(ModifyKind::Name(RenameMode::To)), &pasta)));

        assert!(!importa(&ev(EventKind::Access(AccessKind::Any), Path::new("a/T.md"))));
        assert!(!importa(&ev(EventKind::Modify(ModifyKind::Any), &pasta)));
        assert!(!importa(&ev(EventKind::Create(CreateKind::Any), Path::new("a/foto.jpg"))));
    }

    #[test]
    fn workspace_sem_projetos_da_erro() {
        let raiz = std::env::temp_dir().join(format!("teia-teste-vigia-vazia-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&raiz);
        std::fs::create_dir_all(&raiz).unwrap();
        assert!(vigiar(&raiz, || {}).is_err());
        std::fs::remove_dir_all(&raiz).unwrap();
    }
}
