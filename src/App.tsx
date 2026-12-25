import { useEffect, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { ask, open } from "@tauri-apps/plugin-dialog";
import type { Aviso, Conversao, EstadoPasta, TipoAviso, Visao, Workspace } from "./types";
import Teia from "./views/Teia";
import Pagina from "./views/Pagina";
import BaseDados from "./views/BaseDados";
import Kanban from "./views/Kanban";
import Arquivos from "./views/Arquivos";
import Inicio from "./views/Inicio";
import Avisos from "./views/Avisos";
import CriarProjeto from "./views/CriarProjeto";
import { hoje } from "./datas";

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

function ResumoAvisos({ avisos, tipo, onClick }: { avisos: Aviso[]; tipo: TipoAviso; onClick: () => void }) {
  const lista = avisos.filter((a) => a.tipo === tipo);
  if (lista.length === 0) return null;
  return (
    <>
      {" "}·{" "}
      <button
        type="button"
        className={tipo === "problema" ? "topo-aviso topo-erro" : "topo-aviso topo-corrigido"}
        title={lista.map((a) => `${a.caminho}: ${a.mensagem}`).join("\n")}
        onClick={onClick}
      >
        {lista.length} {ROTULO_AVISO[tipo]}
      </button>
    </>
  );
}

/** Descreve, para a confirmação, a página que a conversão vai criar (AD-038). */
function descreverConversao(aviso: Aviso, c: Conversao, paginas: Workspace["paginas"]) {
  if (c.tipo === "primaria") return `página primária do projeto "${aviso.caminho.split("/")[1]}"`;
  const projeto = paginas.find((p) => p.id === c.projeto)?.titulo ?? c.projeto;
  const tipo = c.tipo === "tarefa" ? "tarefa" : "parte";
  return `${tipo} do projeto "${projeto}", ligada à página primária`;
}


export default function App() {
  const [visao, setVisao] = useState<Visao>("teia");
  const [aberto, setAberto] = useState<({ raiz: string } & Workspace) | null>(null);
  const [erro, setErro] = useState<string | null>(null);
  const [verAvisos, setVerAvisos] = useState(false);
  const [criando, setCriando] = useState(false);
  const [paginaAberta, setPaginaAberta] = useState<string | null>(null);
  const [projetoDaBase, setProjetoDaBase] = useState<string | null>(null);
  const [parteDoKanban, setParteDoKanban] = useState<string | null>(null);

  /** Atalho "Abrir Kanban" (AD-050): escolhe o projeto e a parte e vai para a aba Kanban. */
  function abrirKanban(id: string) {
    const parte = aberto?.paginas.find((p) => p.id === id);
    if (!parte) return;
    setProjetoDaBase(parte.projeto);
    setParteDoKanban(parte.id);
    setVisao("kanban");
  }
  const [ultimo, setUltimo] = useState(() => localStorage.getItem(CHAVE_ULTIMO));

  async function carregar(raiz: string) {
    try {
      const estado = await invoke<EstadoPasta>("verificar_pasta", { raiz });
      if (estado === "sem_estrutura") {
        // Recusar não cria nada e mantém o que estava aberto (RN-03).
        if (!(await confirmarPreparo(raiz))) return;
        await invoke("preparar_workspace", { raiz });
      }
      await reler(raiz);
      localStorage.setItem(CHAVE_ULTIMO, raiz);
      setUltimo(raiz);
      // Sem a vigia o workspace ainda abre; só não se atualiza sozinho.
      invoke("vigiar_workspace", { raiz }).catch((e) => console.warn("vigia de arquivos:", e));
    } catch (e) {
      setErro(String(e));
    }
  }

  /** Lê as páginas de novo; vale o que está nos arquivos (AD-002). */
  async function reler(raiz: string) {
    const dados = await invoke<Workspace>("ler_workspace", { raiz });
    setAberto({ raiz, ...dados });
    setErro(null);
  }

  // Mudanças feitas fora do app aparecem sem reabrir o workspace (mudancas-externas RF-01).
  const raizAberta = aberto?.raiz;
  useEffect(() => {
    if (!raizAberta) return;
    const parar = listen<string>("workspace-mudou", (evento) => {
      if (evento.payload === raizAberta) reler(raizAberta).catch((e) => setErro(String(e)));
    });
    return () => void parar.then((f) => f());
  }, [raizAberta]);

  /** Converte um arquivo sem cabeçalho em página, só depois da confirmação (AD-038). */
  async function converter(aviso: Aviso, tipo: Conversao["tipo"]) {
    if (!aberto || !aviso.conversao) return;
    // Na pasta que não indica o tipo, vale o tipo escolhido no painel (AD-041).
    const conversao: Conversao = { ...aviso.conversao, tipo, escolher_tipo: false };
    const nomeArquivo = aviso.caminho.split("/").pop()?.replace(/\.md$/, "");
    const confirmado = await ask(
      `Converter "${nomeArquivo}" em ${descreverConversao(aviso, conversao, aberto.paginas)}?\n\n` +
        "Só o cabeçalho é acrescentado no início do arquivo; o texto não muda.",
      { title: "Converter em página", kind: "info", okLabel: "Converter", cancelLabel: "Cancelar" },
    );
    if (!confirmado) return;
    try {
      await invoke<string>("converter_arquivo", { raiz: aberto.raiz, caminho: aviso.caminho, conversao });
      await carregar(aberto.raiz);
    } catch (e) {
      setErro(String(e));
    }
  }

  /** Cria um projeto pelo painel "Criar novo"; devolve a mensagem de erro, ou null (criar-projeto). */
  async function criarProjeto(nome: string, propriedades: string[]): Promise<string | null> {
    if (!aberto) return null;
    const raiz = aberto.raiz;
    try {
      if ((await invoke<EstadoPasta>("verificar_pasta", { raiz })) === "sem_estrutura") {
        // A pasta projetos sumiu: perguntar antes de criá-la (RF-07, AD-012).
        const criar = await ask("A pasta projetos não existe neste workspace. Criar a pasta agora?", {
          title: "Criar projeto",
          kind: "warning",
          okLabel: "Criar",
          cancelLabel: "Cancelar",
        });
        if (!criar) return "Nada foi criado: a pasta projetos não existe.";
        await invoke("preparar_workspace", { raiz });
        invoke("vigiar_workspace", { raiz }).catch((e) => console.warn("vigia de arquivos:", e));
      }
      await invoke<string>("criar_projeto", { raiz, nome, propriedades, criado: hoje() });
      await reler(raiz); // aparece na hora, sem esperar a vigia (RF-06)
      setCriando(false);
      return null;
    } catch (e) {
      return String(e);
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
            <ResumoAvisos avisos={aberto.avisos} tipo="problema" onClick={() => setVerAvisos((v) => !v)} />
            <ResumoAvisos avisos={aberto.avisos} tipo="corrigido" onClick={() => setVerAvisos((v) => !v)} />
          </span>
        ) : (
          <span className="topo-info">Nenhum workspace aberto</span>
        )}
        {aberto && (
          <button type="button" className="botao botao-principal" onClick={() => setCriando(true)} disabled={criando}>
            Criar novo
          </button>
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
        <>
          {criando && <CriarProjeto onCriar={criarProjeto} onCancelar={() => setCriando(false)} />}
          {verAvisos && (
            <Avisos avisos={aberto.avisos} onConverter={(a, tipo) => void converter(a, tipo)} onFechar={() => setVerAvisos(false)} />
          )}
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
              {visao === "base" && (
                <BaseDados
                  raiz={aberto.raiz}
                  paginas={aberto.paginas}
                  listas={aberto.listas}
                  projeto={projetoDaBase}
                  onEscolherProjeto={setProjetoDaBase}
                  onAbrir={(id) => {
                    setPaginaAberta(id);
                    setVisao("pagina");
                  }}
                  onAbrirKanban={abrirKanban}
                  onMudou={() => reler(aberto.raiz).catch((e) => setErro(String(e)))}
                />
              )}
              {visao === "kanban" && (
                <Kanban
                  raiz={aberto.raiz}
                  paginas={aberto.paginas}
                  listas={aberto.listas}
                  projeto={projetoDaBase}
                  parte={parteDoKanban}
                  onEscolherProjeto={setProjetoDaBase}
                  onEscolherParte={setParteDoKanban}
                  onAbrir={(id) => {
                    setPaginaAberta(id);
                    setVisao("pagina");
                  }}
                  onMudou={() => reler(aberto.raiz).catch((e) => setErro(String(e)))}
                />
              )}
              {visao === "pagina" && (
                <Pagina
                  raiz={aberto.raiz}
                  paginas={aberto.paginas}
                  listas={aberto.listas}
                  escolhida={paginaAberta}
                  onEscolher={setPaginaAberta}
                  onAbrirKanban={abrirKanban}
                  onMudou={() => reler(aberto.raiz).catch((e) => setErro(String(e)))}
                />
              )}
              {visao === "arquivos" && <Arquivos />}
            </main>
          </div>
        </>
      )}
    </div>
  );
}
