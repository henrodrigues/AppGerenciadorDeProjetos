mod workspace;

use std::path::PathBuf;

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

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_dialog::init())
        .invoke_handler(tauri::generate_handler![ler_workspace, verificar_pasta, preparar_workspace, converter_arquivo])
        .run(tauri::generate_context!())
        .expect("erro ao iniciar o Teia");
}
