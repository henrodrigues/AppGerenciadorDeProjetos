mod criar;
mod vigia;
mod workspace;

use std::path::PathBuf;
use std::sync::Mutex;
use tauri::{AppHandle, Emitter, State};

/// Vigia do workspace aberto. Só há uma: abrir outro workspace troca a vigia.
#[derive(Default)]
struct VigiaAtual(Mutex<Option<vigia::Vigia>>);

/// Lê as páginas do workspace aberto. Chamado pela interface via `invoke`.
#[tauri::command]
fn ler_workspace(raiz: String) -> Result<workspace::Workspace, String> {
    workspace::ler_workspace(&PathBuf::from(raiz))
}

/// Diz se a pasta escolhida já é um workspace ou precisa ser preparada.
#[tauri::command]
fn verificar_pasta(raiz: String) -> Result<workspace::EstadoPasta, String> {
    workspace::verificar_pasta(&PathBuf::from(raiz))
}

/// Cria a estrutura do workspace na pasta, depois de o usuário confirmar (AD-012).
#[tauri::command]
fn preparar_workspace(raiz: String) -> Result<(), String> {
    workspace::preparar_workspace(&PathBuf::from(raiz))
}

/// Converte em página um arquivo sem cabeçalho, depois da confirmação (AD-022, AD-038).
#[tauri::command]
fn converter_arquivo(raiz: String, caminho: String, conversao: workspace::Conversao) -> Result<String, String> {
    workspace::converter_arquivo(&PathBuf::from(raiz), &caminho, &conversao)
}

/// Cria um projeto pelo painel "Criar novo" (`criar-projeto` RF-03 a RF-05) e devolve o
/// caminho de `_projeto.md`. `criado` é a data de hoje no fuso do usuário (AAAA-MM-DD).
#[tauri::command]
fn criar_projeto(raiz: String, nome: String, propriedades: Vec<String>, criado: String) -> Result<String, String> {
    criar::criar_projeto(&PathBuf::from(raiz), &nome, &propriedades, &criado)
}

/// Passa a vigiar o workspace aberto (`mudancas-externas` RF-01). A cada mudança de fora,
/// emite o evento `workspace-mudou` com a raiz, e a interface relê as páginas.
#[tauri::command]
fn vigiar_workspace(app: AppHandle, atual: State<'_, VigiaAtual>, raiz: String) -> Result<(), String> {
    let mut atual = atual.0.lock().map_err(|_| "a vigia de arquivos parou".to_string())?;
    *atual = None; // para a vigia do workspace anterior
    let caminho = PathBuf::from(&raiz);
    *atual = Some(vigia::vigiar(&caminho, move || {
        let _ = app.emit("workspace-mudou", &raiz);
    })?);
    Ok(())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_dialog::init())
        .manage(VigiaAtual::default())
        .invoke_handler(tauri::generate_handler![
            ler_workspace,
            verificar_pasta,
            preparar_workspace,
            converter_arquivo,
            criar_projeto,
            vigiar_workspace
        ])
        .run(tauri::generate_context!())
        .expect("erro ao iniciar o Teia");
}
