import { useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { ask, open } from "@tauri-apps/plugin-dialog";
import type { Aviso, EstadoPasta, TipoAviso, Visao, Workspace } from "./types";
import Teia from "./views/Teia";
import Pagina from "./views/Pagina";
import BaseDados from "./views/BaseDados";
import Kanban from "./views/Kanban";
import Arquivos from "./views/Arquivos";
import Inicio from "./views/Inicio";

const NAV: { id: Visao; rotulo: string }[] = [
  { id: "teia", rotulo: "Teia" },
  { id: "base", rotulo: "Base de dados" },
  { id: "kanban", rotulo: "Kanban" },
  { id: "pagina", rotulo: "Página" },
  { id: "arquivos", rotulo: "Arquivos" },
];

const CHAVE_ULTIMO = "teia.ultimoWorkspace";

function nomeDaPasta(raiz: string) {
  return raiz.split(/[\\/]/).filter(Boolean).pop() ?? raiz;
}

/** Pergunta se pode criar a estrutura numa pasta que ainda não é workspace (AD-012). */
function confirmarPreparo(raiz: string) {
  return ask(
    `A pasta "${nomeDaPasta(raiz)}" ainda não é um workspace do Teia.\n\n` +
      "Criar nela as pastas projetos, arquivos e .app? Nada do que já está na pasta é alterado.",
    { title: "Preparar pasta", kind: "info", okLabel: "Criar", cancelLabel: "Cancelar" },
  );
}

const ROTULO_AVISO: Record<TipoAviso, string> = { problema: "com problema", corrigido: "corrigido" };

function ResumoAvisos({ avisos, tipo }: { avisos: Aviso[]; tipo: TipoAviso }) {
  const lista = avisos.filter((a) => a.tipo === tipo);
  if (lista.length === 0) return null;
  return (
    <span
      className={tipo === "problema" ? "topo-erro" : "topo-corrigido"}
      title={lista.map((a) => `${a.caminho}: ${a.mensagem}`).join("\n")}
    >
      {" "}· {lista.length} {ROTULO_AVISO[tipo]}
    </span>
  );
}

export default function App() {
  const [visao, setVisao] = useState<Visao>("teia");
  const [aberto, setAberto] = useState<({ raiz: string } & Workspace) | null>(null);
  const [erro, setErro] = useState<string | null>(null);
  const [ultimo, setUltimo] = useState(() => localStorage.getItem(CHAVE_ULTIMO));

  async function carregar(raiz: string) {
    try {
      const estado = await invoke<EstadoPasta>("verificar_pasta", { raiz });
      if (estado === "sem_estrutura") {
        // Recusar não cria nada e mantém o que estava aberto (RN-03).
        if (!(await confirmarPreparo(raiz))) return;
        await invoke("preparar_workspace", { raiz });
      }
      const dados = await invoke<Workspace>("ler_workspace", { raiz });
      setAberto({ raiz, ...dados });
      setErro(null);
      localStorage.setItem(CHAVE_ULTIMO, raiz);
      setUltimo(raiz);
    } catch (e) {
      setErro(String(e));
    }
  }

  async function escolherPasta() {
    const pasta = await open({ directory: true, title: "Abrir workspace" });
    if (typeof pasta === "string") await carregar(pasta);
  }

  const nome = aberto && nomeDaPasta(aberto.raiz);

  return (
    <div className="app">
      <header className="topo">
        <span className="marca">● Teia</span>
        {aberto && erro ? (
          <span className="topo-info topo-erro">{erro}</span>
        ) : aberto ? (
          <span className="topo-info" title={aberto.raiz}>
            {nome} · {aberto.paginas.length} páginas
            <ResumoAvisos avisos={aberto.avisos} tipo="problema" />
            <ResumoAvisos avisos={aberto.avisos} tipo="corrigido" />
          </span>
        ) : (
          <span className="topo-info">Nenhum workspace aberto</span>
        )}
        {aberto && (
          <button type="button" className="botao" onClick={() => void escolherPasta()}>
            Abrir pasta…
          </button>
        )}
      </header>
      {!aberto ? (
        <Inicio
          ultimo={ultimo}
          erro={erro}
          onAbrirUltimo={() => ultimo && void carregar(ultimo)}
          onEscolherPasta={() => void escolherPasta()}
        />
      ) : (
        <div className="corpo">
          <nav className="lateral" aria-label="Navegação">
            {NAV.map((item) => (
              <button
                key={item.id}
                type="button"
                className={item.id === visao ? "nav ativo" : "nav"}
                onClick={() => setVisao(item.id)}
              >
                {item.rotulo}
              </button>
            ))}
          </nav>
          <main className="conteudo">
            {visao === "teia" && <Teia />}
            {visao === "base" && <BaseDados />}
            {visao === "kanban" && <Kanban />}
            {visao === "pagina" && <Pagina />}
            {visao === "arquivos" && <Arquivos />}
          </main>
        </div>
      )}
    </div>
  );
}
