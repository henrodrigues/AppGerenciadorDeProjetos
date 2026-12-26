// Tela Página (editor-de-pagina, fase 1): lista provisória de páginas, até existir a base de
// dados, e o painel de propriedades da página escolhida (RF-01, RF-05, RF-07).
// Toda mudança vai direto para o arquivo (RN-04); a tela relê o workspace em seguida.
import { useEffect, useMemo, useRef, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { ask } from "@tauri-apps/plugin-dialog";
import EditorDeConteudo from "../editor/EditorDeConteudo";
import { GravacaoAutomatica, mudancaExterna } from "../editor/gravacao";
import type { Listas, Pagina as PaginaT } from "../types";
import { DaLista, Texto, TipoDaPagina, lerTags, useEdicao } from "./campos";
import { podeVirarParte } from "../base/grade";

interface Props {
  raiz: string;
  paginas: PaginaT[];
  listas: Listas;
  /** Página aberta (id), guardada pelo App para a base de dados poder abrir uma página. */
  escolhida: string | null;
  onEscolher: (id: string) => void;
  /** Abre o Kanban da parte (AD-050). */
  onAbrirKanban: (id: string) => void;
  /** Relê o workspace depois de gravar. */
  onMudou: () => Promise<void>;
}

const TIPOS: Record<PaginaT["tipo"], string> = { primaria: "Página do projeto", parte: "Parte", tarefa: "Tarefa" };

export default function Pagina({ raiz, paginas, listas, escolhida, onEscolher, onAbrirKanban, onMudou }: Props) {
  const pagina = paginas.find((p) => p.id === escolhida);

  return (
    <div className="pagina-tela">
      <ListaDePaginas paginas={paginas} escolhida={escolhida} onEscolher={onEscolher} />
      <div className="pagina-area">
        {pagina ? (
          <Propriedades
            key={pagina.id}
            raiz={raiz}
            pagina={pagina}
            projeto={paginas.find((p) => p.id === pagina.projeto && p.tipo === "primaria")}
            podeVirarParte={podeVirarParte(pagina, paginas)}
            listas={listas}
            onAbrirKanban={onAbrirKanban}
            onMudou={onMudou}
          />
        ) : (
          <p className="pagina-vazia">Escolha uma página na lista.</p>
        )}
      </div>
    </div>
  );
}

/** Projetos e suas páginas; partes primeiro, depois tarefas, em ordem de título. */
function ListaDePaginas({
  paginas,
  escolhida,
  onEscolher,
}: {
  paginas: PaginaT[];
  escolhida: string | null;
  onEscolher: (id: string) => void;
}) {
  const porTitulo = (a: PaginaT, b: PaginaT) => a.titulo.localeCompare(b.titulo, "pt-BR");
  const primarias = paginas.filter((p) => p.tipo === "primaria").sort(porTitulo);
  const ids = new Set(primarias.map((p) => p.id));
  const soltas = paginas.filter((p) => p.tipo !== "primaria" && !ids.has(p.projeto)).sort(porTitulo);
  const filhas = (id: string) =>
    paginas
      .filter((p) => p.projeto === id && p.tipo !== "primaria")
      .sort((a, b) => (a.tipo === b.tipo ? porTitulo(a, b) : a.tipo === "parte" ? -1 : 1));

  const item = (p: PaginaT, classe: string) => (
    <li key={p.id}>
      <button
        type="button"
        className={`${classe}${p.id === escolhida ? " ativo" : ""}`}
        title={p.caminho}
        onClick={() => onEscolher(p.id)}
      >
        {p.tipo === "parte" && <span className="pagina-marca">◆</span>}
        {p.titulo}
      </button>
    </li>
  );

  return (
    <nav className="pagina-lista" aria-label="Páginas">
      {primarias.length === 0 && soltas.length === 0 && <p className="pagina-vazia">Nenhuma página ainda.</p>}
      {primarias.map((pr) => (
        <ul key={pr.id}>
          {item(pr, "pagina-item pagina-projeto")}
          {filhas(pr.id).map((p) => item(p, "pagina-item"))}
        </ul>
      ))}
      {soltas.length > 0 && (
        <ul>
          <li className="pagina-grupo">Sem projeto</li>
          {soltas.map((p) => item(p, "pagina-item"))}
        </ul>
      )}
    </nav>
  );
}

/** Painel de propriedades no topo da página (RF-05). `id` não se edita; tarefa isolada pode virar parte (AD-049). */
function Propriedades({
  raiz,
  pagina,
  projeto,
  listas,
  podeVirarParte,
  onAbrirKanban,
  onMudou,
}: {
  raiz: string;
  pagina: PaginaT;
  projeto?: PaginaT;
  podeVirarParte: boolean;
  listas: Listas;
  onAbrirKanban: (id: string) => void;
  onMudou: () => Promise<void>;
}) {
  const edicao = useEdicao(raiz, listas, onMudou);
  const erro = edicao.erro;
  const gravar = (campo: string, valor: string | string[] | null) => edicao.gravar(pagina, campo, valor);
  const gravarDaLista = (campo: "status" | "prioridade", valor: string) => edicao.gravarDaLista(pagina, campo, valor);

  const primaria = pagina.tipo === "primaria";

  return (
    <article className="pagina-doc">
      {primaria ? (
        <h1 className="pagina-titulo-fixo" title="O título do projeto é o nome da pasta">
          {pagina.titulo}
        </h1>
      ) : (
        <Texto
          key={`titulo:${pagina.titulo}`}
          className="pagina-titulo"
          valor={pagina.titulo}
          rotulo="Título"
          onGravar={(t) => edicao.renomear(pagina, t)}
        />
      )}
      {erro && <p className="criar-erro topo-erro">{erro}</p>}

      <dl className="propriedades">
        <dt>Tipo</dt>
        <dd>
          <TipoDaPagina
            pagina={pagina}
            rotulo={TIPOS[pagina.tipo]}
            className="prop-fixa"
            podeMudar={podeVirarParte}
            onVirarParte={() => edicao.virarParte(pagina)}
          />
          {pagina.tipo === "parte" && (
            <button type="button" className="botao prop-kanban" onClick={() => onAbrirKanban(pagina.id)}>
              Abrir Kanban
            </button>
          )}
        </dd>
        {!primaria && (
          <>
            <dt>Projeto</dt>
            <dd className="prop-fixa">{projeto?.titulo ?? "—"}</dd>
          </>
        )}
        <dt>Status</dt>
        <dd>
          <DaLista campo="status" valor={pagina.status} opcoes={listas.status} onGravar={gravarDaLista} />
        </dd>
        <dt>Prioridade</dt>
        <dd>
          <DaLista campo="prioridade" valor={pagina.prioridade} opcoes={listas.prioridade} onGravar={gravarDaLista} />
        </dd>
        <dt>Prazo</dt>
        <dd>
          <input
            key={`prazo:${pagina.prazo ?? ""}`}
            type="date"
            className="prop-campo"
            defaultValue={pagina.prazo ?? ""}
            aria-label="Prazo"
            onBlur={(e) => e.target.value !== (pagina.prazo ?? "") && void gravar("prazo", e.target.value || null)}
          />
        </dd>
        <dt>Tags</dt>
        <dd>
          <Texto
            key={`tags:${pagina.tags.join(",")}`}
            className="prop-campo"
            valor={pagina.tags.join(", ")}
            rotulo="Tags"
            dica="separe com vírgulas"
            onGravar={(t) =>
              t === pagina.tags.join(", ")
                ? Promise.resolve()
                : gravar("tags", lerTags(t))
            }
          />
        </dd>
        {pagina.criado && (
          <>
            <dt>Criado em</dt>
            <dd className="prop-fixa">{pagina.criado}</dd>
          </>
        )}
        <dt>id</dt>
        <dd className="prop-fixa prop-id" title="O id identifica a página e nunca muda">
          {pagina.id}
        </dd>
      </dl>

      <Conteudo raiz={raiz} caminho={pagina.caminho} />
    </article>
  );
}

type Situacao = "salvo" | "pendente" | "salvando" | { erro: string };

/**
 * Conteúdo da página no editor em blocos (RF-02, RF-04, RF-06). Grava sozinho após a pausa e,
 * se o arquivo mudar fora do app, recarrega ou pergunta qual versão manter (AD-015).
 * Montado de novo a cada página (a `key` do painel é o id).
 */
function Conteudo({ raiz, caminho }: { raiz: string; caminho: string }) {
  const [inicial, setInicial] = useState<string | null>(null);
  const [versao, setVersao] = useState(0);
  const [situacao, setSituacao] = useState<Situacao>("salvo");
  const base = useRef(""); // última versão lida ou gravada
  const atual = useRef(""); // o que está no editor
  const caminhoAtual = useRef(caminho); // a página pode ser renomeada com o editor aberto
  caminhoAtual.current = caminho;

  const gravacao = useMemo(
    () =>
      new GravacaoAutomatica((texto) => {
        setSituacao("salvando");
        invoke("gravar_corpo", { raiz, caminho: caminhoAtual.current, corpo: texto })
          .then(() => {
            base.current = texto;
            setSituacao(atual.current === texto ? "salvo" : "pendente");
          })
          .catch((e) => setSituacao({ erro: String(e) }));
      }),
    [raiz],
  );

  function mostrar(texto: string) {
    base.current = texto;
    atual.current = texto;
    setInicial(texto);
    setVersao((v) => v + 1);
    setSituacao("salvo");
  }

  useEffect(() => {
    let vivo = true;
    invoke<string>("ler_corpo", { raiz, caminho: caminhoAtual.current })
      .then((texto) => vivo && mostrar(texto))
      .catch((e) => vivo && setSituacao({ erro: String(e) }));
    return () => {
      vivo = false;
      gravacao.agora(); // trocar de página não perde o que foi digitado
    };
  }, [raiz, gravacao]);

  // Arquivo alterado fora do app com a página aberta (mudancas-externas RF-03).
  useEffect(() => {
    let perguntando = false;
    async function verificar() {
      if (perguntando) return;
      let disco: string;
      try {
        disco = await invoke<string>("ler_corpo", { raiz, caminho: caminhoAtual.current });
      } catch {
        return; // renomeada ou apagada: a lista de páginas cuida disso
      }
      const decisao = mudancaExterna(base.current, atual.current, disco);
      if (decisao === "recarregar") {
        mostrar(disco);
      } else if (decisao === "perguntar") {
        perguntando = true;
        const manterTeia = await ask(
          "Esta página foi alterada fora do Teia enquanto você editava.\n\nQual versão você quer manter? A outra será descartada.",
          { title: "Página alterada fora do Teia", kind: "warning", okLabel: "Manter a do Teia", cancelLabel: "Usar a do arquivo" },
        );
        perguntando = false;
        if (manterTeia) {
          gravacao.mudou(atual.current);
          gravacao.agora();
        } else {
          gravacao.descartar();
          mostrar(disco);
        }
      }
    }
    const parar = listen("workspace-mudou", () => void verificar());
    return () => void parar.then((f) => f());
  }, [raiz, gravacao]);

  function mudou(texto: string) {
    atual.current = texto;
    if (texto === base.current) {
      gravacao.descartar();
      setSituacao("salvo");
    } else {
      gravacao.mudou(texto);
      setSituacao("pendente");
    }
  }

  const rotulo =
    typeof situacao === "object"
      ? `Não foi possível gravar: ${situacao.erro}`
      : { salvo: "Salvo", pendente: "Alterações não salvas…", salvando: "Salvando…" }[situacao];

  return (
    <section className="conteudo-pagina" aria-label="Conteúdo da página">
      <p className={typeof situacao === "object" ? "conteudo-situacao topo-erro" : "conteudo-situacao"}>{rotulo}</p>
      {inicial !== null && <EditorDeConteudo key={versao} raiz={raiz} caminho={caminho} conteudo={inicial} onMudou={mudou} />}
    </section>
  );
}
