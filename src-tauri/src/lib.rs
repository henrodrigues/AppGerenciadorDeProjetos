mod workspace;

use std::path::PathBuf;

/// Lista as páginas .md do workspace aberto. Chamado pela interface via `invoke`.
#[tauri::command]
fn listar_paginas(raiz: String) -> Result<Vec<workspace::ArquivoPagina>, String> {
    workspace::listar_paginas(&PathBuf::from(raiz))
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![listar_paginas])
        .run(tauri::generate_context!())
        .expect("erro ao iniciar o Teia");
}
