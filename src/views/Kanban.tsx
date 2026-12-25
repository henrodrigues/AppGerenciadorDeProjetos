// Tela Kanban (kanban-da-parte RF-01 a RF-07): as tarefas de uma parte em colunas por status
// (AD-048). Projeto e parte vêm dos seletores ou do atalho "Abrir Kanban" (AD-050). Arrastar um
// cartão grava o novo status; o botão de cada coluna cria uma tarefa com aquele status (AD-029).
import { useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { hoje } from "../datas";
import type { Listas, Pagina } from "../types";
import { Texto, useEdicao } from "./campos";
import { corDaEtiqueta, projetos } from "../base/grade";
import { SEM_STATUS, cartoesDaParte, colunasDoQuadro, partesDoProjeto } from "../kanban/quadro";

interface Props {
  raiz: string;
  paginas: Pagina[];
  listas: Listas;
  /** Projeto escolhido (id da primária), o mesmo da aba Base de dados. */
  projeto: string | null;
  /** Parte escolhida (id). */
  parte: string | null;
  onEscolherProjeto: (id: string) => void;
  onEscolherParte: (id: string) => void;
  /** Abre a página na aba Página (RF-05). */
  onAbrir: (id: string) => void;
  onMudou: () => Promise<void>;
}

export default function Kanban({
  raiz,
  paginas,
  listas,
  projeto,
  parte,
  onEscolherProjeto,
  onEscolherParte,
  onAbrir,
  onMudou,
}: Props) {
  const edicao = useEdicao(raiz, listas, onMudou);
  /** Cartão sendo arrastado (id) e coluna sob ele, para destacar o destino. */
  const [arrastando, setArrastando] = useState<string | null>(null);
  const [sobre, setSobre] = useState<string | null>(null);
  /** Caminho da tarefa recém-criada, para o título dela já vir em edição. */
  const [nova, setNova] = useState<string | null>(null);
  const [erroNova, setErroNova] = useState<string | null>(null);
  const lista = projetos(paginas);
  const primaria = lista.find((p) => p.id === projeto) ?? lista[0];
  if (!primaria) {
    return (
      <section className="vazio">
        <h1>Kanban</h1>
        <p>Nenhum projeto ainda. Use "Criar novo" para criar o primeiro.</p>
      </section>
    );
  }
  const partes = partesDoProjeto(paginas, primaria.id);
  const escolhida = partes.find((p) => p.id === parte) ?? partes[0];
  const cartoes = escolhida ? cartoesDaParte(paginas, escolhida) : [];

  /** Soltar um cartão numa coluna grava o status dela no arquivo (RF-06, RN-02). */
  async function soltar(status: string, id: string) {
    setArrastando(null);
    setSobre(null);
    const cartao = cartoes.find((c) => c.id === id);
    if (!cartao || (cartao.status ?? SEM_STATUS) === status) return;
    await edicao.gravar(cartao, "status", status || null);
  }

  /** Nova tarefa na parte, com o status da coluna (RF-07). */
  async function criarTarefa(status: string) {
    try {
      const caminho = await invoke<string>("criar_tarefa_da_parte", {
        raiz,
        parte: escolhida!.caminho,
        status: status || null,
        criado: hoje(),
      });
      setErroNova(null);
      setNova(caminho);
    } catch (e) {
      setErroNova(String(e));
    }
    await onMudou(); // aparece na hora, sem esperar a vigia
  }

  return (
    <section className="base kanban">
      <header className="base-topo">
        <select
          className="base-projeto"
          aria-label="Projeto"
          value={primaria.id}
          onChange={(e) => onEscolherProjeto(e.target.value)}
        >
          {lista.map((p) => (
            <option key={p.id} value={p.id}>
              {p.titulo}
            </option>
          ))}
        </select>
        {escolhida && (
          <>
            <select
              className="base-projeto kanban-parte"
              aria-label="Parte"
              value={escolhida.id}
              onChange={(e) => onEscolherParte(e.target.value)}
            >
              {partes.map((p) => (
                <option key={p.id} value={p.id}>
                  ◆ {p.titulo}
                </option>
              ))}
            </select>
            <button type="button" className="botao" onClick={() => onAbrir(escolhida.id)}>
              Abrir página da parte
            </button>
            <span className="base-contagem">
              {cartoes.length} {cartoes.length === 1 ? "cartão" : "cartões"}
            </span>
          </>
        )}
      </header>
      {(erroNova ?? edicao.erro) && <p className="criar-erro topo-erro">{erroNova ?? edicao.erro}</p>}

      {!escolhida ? (
        <p className="base-vazia kanban-aviso">
          Este projeto ainda não tem partes. Na Base de dados, crie uma com "+ Nova linha" → Parte ou transforme uma
          tarefa em parte pela coluna Tipo.
        </p>
      ) : (
        <div className="kanban-quadro">
          {colunasDoQuadro(cartoes, listas).map((coluna) => (
            <section
              key={coluna.status}
              className={`kanban-coluna${sobre === coluna.status && arrastando ? " kanban-destino" : ""}`}
              aria-label={coluna.status || "Sem status"}
              onDragOver={(e) => {
                if (!arrastando) return;
                e.preventDefault();
                e.dataTransfer.dropEffect = "move";
                if (sobre !== coluna.status) setSobre(coluna.status);
              }}
              onDragLeave={(e) => {
                if (!e.currentTarget.contains(e.relatedTarget as Node | null)) setSobre(null);
              }}
              onDrop={(e) => {
                e.preventDefault();
                const id = e.dataTransfer.getData("text/plain") || arrastando;
                if (id) void soltar(coluna.status, id);
              }}
            >
              <h2 className="kanban-titulo">
                {coluna.status === SEM_STATUS ? (
                  <span className="kanban-sem">Sem status</span>
                ) : (
                  <span className={`etiqueta etiqueta-${corDaEtiqueta(coluna.status, listas.status)}`}>
                    {coluna.status}
                  </span>
                )}
                <span className="kanban-conta">{coluna.cartoes.length}</span>
              </h2>
              {coluna.cartoes.map((c) =>
                c.caminho === nova ? (
                  <div key={c.id} className="kanban-cartao kanban-cartao-novo">
                    <Texto
                      key={`titulo:${c.titulo}`}
                      className="kanban-campo"
                      valor={c.titulo}
                      rotulo="Título da nova tarefa"
                      autoFocus
                      onGravar={(t) => {
                        setNova(null);
                        return edicao.renomear(c, t);
                      }}
                    />
                  </div>
                ) : (
                  <Cartao
                    key={c.id}
                    pagina={c}
                    listas={listas}
                    arrastado={arrastando === c.id}
                    onArrastar={(sim) => {
                      setArrastando(sim ? c.id : null);
                      if (!sim) setSobre(null);
                    }}
                    onAbrir={() => onAbrir(c.id)}
                  />
                ),
              )}
              <button type="button" className="kanban-nova" onClick={() => void criarTarefa(coluna.status)}>
                + Nova tarefa
              </button>
            </section>
          ))}
        </div>
      )}
    </section>
  );
}

/** Cartão: título e, como etiquetas, prioridade, prazo e tags (RF-04). Clique abre a página; arrasta (RF-06). */
function Cartao({
  pagina,
  listas,
  arrastado,
  onArrastar,
  onAbrir,
}: {
  pagina: Pagina;
  listas: Listas;
  arrastado: boolean;
  onArrastar: (sim: boolean) => void;
  onAbrir: () => void;
}) {
  const temDetalhes = pagina.prioridade || pagina.prazo || pagina.tags.length > 0;
  return (
    <div
      role="button"
      tabIndex={0}
      draggable
      className={`kanban-cartao${arrastado ? " kanban-arrastado" : ""}`}
      title="Abrir a página (ou arraste para outra coluna)"
      onClick={onAbrir}
      onKeyDown={(e) => (e.key === "Enter" || e.key === " ") && (e.preventDefault(), onAbrir())}
      onDragStart={(e) => {
        e.dataTransfer.setData("text/plain", pagina.id);
        e.dataTransfer.effectAllowed = "move";
        onArrastar(true);
      }}
      onDragEnd={() => onArrastar(false)}
    >
      <span className="kanban-cartao-titulo">
        {pagina.tipo === "parte" && <span className="pagina-marca">◆ </span>}
        {pagina.titulo}
      </span>
      {temDetalhes && (
        <span className="kanban-detalhes">
          {pagina.prioridade && (
            <span className={`etiqueta etiqueta-${corDaEtiqueta(pagina.prioridade, listas.prioridade)}`}>
              {pagina.prioridade}
            </span>
          )}
          {pagina.prazo && <span className="kanban-prazo">{pagina.prazo.split("-").reverse().join("/")}</span>}
          {pagina.tags.map((t) => (
            <span key={t} className={`etiqueta etiqueta-${corDaEtiqueta(t)}`}>
              {t}
            </span>
          ))}
        </span>
      )}
    </div>
  );
}
