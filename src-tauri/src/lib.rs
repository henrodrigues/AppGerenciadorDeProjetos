mod workspace;

use std::path::PathBuf;

/// Lê as páginas do workspace aberto. Chamado pela interface via `invoke`.
#[tauri::command]
fn ler_workspace(raiz: String) -> Result<workspace::Workspace, String> {
    workspace::ler_workspace(&PathBuf::from(raiz))
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_dialog::init())
        .invoke_handler(tauri::generate_handler![ler_workspace])
        .run(tauri::generate_context!())
        .expect("erro ao iniciar o Teia");
}
