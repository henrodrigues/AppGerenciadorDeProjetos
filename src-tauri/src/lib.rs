mod criar;
mod editar;
mod imagens;
mod listas;
mod vigia;
mod workspace;

use std::path::PathBuf;
use std::sync::Mutex;
use tauri::{AppHandle, Emitter, State};

/// Vigia do workspace aberto. Só há uma: abrir outro workspace troca a vigia.
#[derive(Default)]
struct VigiaAtual(Mutex<Option<vigia::Vigia>>);

/// Workspace lido mais as listas de valores (AD-045). Espelha `Workspace` em `src/types.ts`.
#[derive(serde::Serialize)]
struct WorkspaceAberto {
    #[serde(flatten)]
    ws: workspace::Workspace,
    listas: listas::Listas,
}

/// Lê as páginas do workspace aberto e sincroniza as listas de valores (AD-039).
#[tauri::command]
fn ler_workspace(raiz: String) -> Result<WorkspaceAberto, String> {
    let raiz = PathBuf::from(raiz);
    let mut ws = workspace::ler_workspace(&raiz)?;
    let (listas, aviso) = listas::sincronizar(&raiz, &ws.paginas);
    ws.avisos.extend(aviso);
    Ok(WorkspaceAberto { ws, listas })
}

/// Grava uma propriedade da página pelo painel (`editor-de-pagina` RF-05). `valor` nulo ou
/// vazio tira a propriedade do cabeçalho.
#[tauri::command]
fn gravar_propriedade(raiz: String, caminho: String, campo: String, valor: Option<editar::Valor>) -> Result<(), String> {
    editar::gravar_propriedade(&PathBuf::from(raiz), &caminho, &campo, valor.as_ref())
}

/// Renomeia a página pelo novo título e devolve o caminho novo (AD-025, AD-033).
#[tauri::command]
fn renomear_pagina(raiz: String, caminho: String, titulo: String) -> Result<String, String> {
    editar::renomear_pagina(&PathBuf::from(raiz), &caminho, &titulo)
}

/// Tarefa isolada vira parte; o arquivo vai para `partes/` (AD-049). Devolve o caminho novo.
#[tauri::command]
fn virar_parte(raiz: String, caminho: String) -> Result<String, String> {
    editar::virar_parte(&PathBuf::from(raiz), &caminho)
}

/// Conteúdo da página para o editor, sem o cabeçalho (`editor-de-pagina` RF-01).
#[tauri::command]
fn ler_corpo(raiz: String, caminho: String) -> Result<String, String> {
    editar::ler_corpo(&PathBuf::from(raiz), &caminho)
}

/// Grava o conteúdo vindo do editor; o cabeçalho fica igual (RF-04, AD-013).
#[tauri::command]
fn gravar_corpo(raiz: String, caminho: String, corpo: String) -> Result<bool, String> {
    editar::gravar_corpo(&PathBuf::from(raiz), &caminho, &corpo)
}

/// Inclui um valor novo na lista de `status` ou `prioridade` (AD-010, AD-045).
/// Copia uma imagem para `arquivos/<projeto>/` e devolve o caminho para a página (RF-03, AD-034).
#[tauri::command]
fn gravar_imagem(raiz: String, caminho: String, nome: String, dados: String) -> Result<String, String> {
    imagens::gravar_imagem(&PathBuf::from(raiz), &caminho, &nome, &dados)
}

/// Imagem apontada pela página, como `data:` URL para o editor mostrar.
#[tauri::command]
fn ler_imagem(raiz: String, caminho: String, url: String) -> Result<String, String> {
    imagens::ler_imagem(&PathBuf::from(raiz), &caminho, &url)
}

#[tauri::command]
fn incluir_valor(raiz: String, campo: String, valor: String) -> Result<listas::Listas, String> {
    listas::incluir_valor(&PathBuf::from(raiz), &campo, &valor)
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

/// Nova linha da base de dados: cria tarefa ou parte ligada à primária (`base-de-dados` RF-07).
#[tauri::command]
fn criar_pagina(raiz: String, primaria: String, tipo: String, criado: String) -> Result<String, String> {
    criar::criar_pagina(&PathBuf::from(raiz), &primaria, &tipo, &criado)
}

/// Nova tarefa pelo Kanban da parte, com o status da coluna (`kanban-da-parte` RF-07).
#[tauri::command]
fn criar_tarefa_da_parte(raiz: String, parte: String, status: Option<String>, criado: String) -> Result<String, String> {
    criar::criar_tarefa_da_parte(&PathBuf::from(raiz), &parte, status.as_deref(), &criado)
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
            criar_pagina,
            criar_tarefa_da_parte,
            gravar_propriedade,
            renomear_pagina,
            virar_parte,
            incluir_valor,
            ler_corpo,
            gravar_corpo,
            gravar_imagem,
            ler_imagem,
            vigiar_workspace
        ])
        .run(tauri::generate_context!())
        .expect("erro ao iniciar o Teia");
}
