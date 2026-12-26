// Tela Kanban (kanban-da-parte RF-01 a RF-09): as tarefas de uma parte em colunas por status
// (AD-048). Projeto e parte vêm dos seletores ou do atalho "Abrir Kanban" (AD-050). Arrastar um
// cartão grava o novo status; o botão de cada coluna cria uma tarefa com aquele status (AD-029).
import { useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { hoje } from "../datas";
import type { Listas, Pagina } from "../types";
import { Texto, TipoDaPagina, useEdicao } from "./campos";
import { corDaEtiqueta, podeVirarParte, projetos } from "../base/grade";
import {
  SEM_STATUS,
  cartoesDaParte,
  colunasDaParte,
  colunasDoQuadro,
  moverColuna,
  nomeComCaminho,
  partesEmArvore,
} from "../kanban/quadro";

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
  const [editandoColunas, setEditandoColunas] = useState(false);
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
  const arvore = partesEmArvore(paginas, primaria.id);
  const noEscolhido = arvore.find((n) => n.parte.id === parte) ?? arvore[0];
  const escolhida = noEscolhido?.parte;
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
              {arvore.map((n) => (
                <option key={n.parte.id} value={n.parte.id}>
                  ◆ {nomeComCaminho(n.caminho)}
                </option>
              ))}
            </select>
            <button type="button" className="botao" onClick={() => onAbrir(escolhida.id)}>
              Abrir página da parte
            </button>
            <span className="kanban-colunas">
              <button
                type="button"
                className="botao"
                aria-expanded={editandoColunas}
                onClick={() => setEditandoColunas((v) => !v)}
              >
                Colunas
              </button>
              {editandoColunas && (
                <PainelColunas
                  parte={escolhida}
                  listas={listas}
                  cartoes={cartoes}
                  onGravar={(colunas) => edicao.gravar(escolhida, "colunas", colunas)}
                  onNovoValor={async (valor) => {
                    try {
                      await invoke("incluir_valor", { raiz, campo: "status", valor });
                    } catch (e) {
                      setErroNova(String(e));
                    }
                  }}
                  onFechar={() => setEditandoColunas(false)}
                />
              )}
            </span>
            <span className="base-contagem">
              {cartoes.length} {cartoes.length === 1 ? "cartão" : "cartões"}
            </span>
          </>
        )}
      </header>
      {noEscolhido && (
        <nav className="kanban-caminho" aria-label="Caminho da parte">
          <span>{primaria.titulo}</span>
          {noEscolhido.caminho.map((p) => (
            <span key={p.id} className="kanban-nivel">
              <span className="kanban-separador">›</span>
              {p.id === escolhida!.id ? (
                <strong aria-current="page">◆ {p.titulo}</strong>
              ) : (
                <button type="button" className="kanban-link" onClick={() => onEscolherParte(p.id)}>
                  ◆ {p.titulo}
                </button>
              )}
            </span>
          ))}
        </nav>
      )}
      {(erroNova ?? edicao.erro) && <p className="criar-erro topo-erro">{erroNova ?? edicao.erro}</p>}

      {!escolhida ? (
        <p className="base-vazia kanban-aviso">
          Este projeto ainda não tem partes. Na Base de dados, crie uma com "+ Nova linha" → Parte ou transforme uma
          tarefa em parte pela coluna Tipo.
        </p>
      ) : (
        <div className="kanban-quadro">
          {colunasDoQuadro(cartoes, colunasDaParte(escolhida, listas)).map((coluna) => (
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
                    podeVirarParte={podeVirarParte(c, paginas)}
                    onVirarParte={() => edicao.virarParte(c)}
                    onAbrirKanban={() => onEscolherParte(c.id)}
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
  podeVirarParte,
  onVirarParte,
  onAbrirKanban,
  arrastado,
  onArrastar,
  onAbrir,
}: {
  pagina: Pagina;
  listas: Listas;
  podeVirarParte: boolean;
  onVirarParte: () => Promise<void>;
  onAbrirKanban: () => void;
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
      {/* tarefa vira subparte (AD-054); subparte abre o próprio Kanban (parte-aninhada RF-04) */}
      {(podeVirarParte || pagina.tipo === "parte") && (
        <span
          className="kanban-rodape"
          onClick={(e) => e.stopPropagation()}
          onKeyDown={(e) => e.stopPropagation()}
        >
          {pagina.tipo === "parte" ? (
            <button type="button" className="base-kanban" onClick={onAbrirKanban}>
              Abrir Kanban
            </button>
          ) : (
            <TipoDaPagina
              pagina={pagina}
              rotulo="Tarefa"
              className="kanban-tipo"
              podeMudar
              onVirarParte={onVirarParte}
            />
          )}
        </span>
      )}
    </div>
  );
}

/**
 * Painel "Colunas" (RF-08, AD-051): escolhe quais valores de status viram colunas da parte e em
 * que ordem. Grava em `colunas: [...]` no arquivo da parte; "Voltar ao padrão" tira o campo.
 */
function PainelColunas({
  parte,
  listas,
  cartoes,
  onGravar,
  onNovoValor,
  onFechar,
}: {
  parte: Pagina;
  listas: Listas;
  cartoes: Pagina[];
  onGravar: (colunas: string[] | null) => Promise<void>;
  onNovoValor: (valor: string) => Promise<void>;
  onFechar: () => void;
}) {
  const atuais = colunasDaParte(parte, listas);
  const disponiveis = listas.status.filter((s) => !atuais.includes(s));
  const [novo, setNovo] = useState("");
  const usadas = (status: string) => cartoes.filter((c) => c.status === status).length;

  async function incluir(valor: string) {
    const v = valor.trim();
    if (!v || atuais.includes(v)) return;
    if (!listas.status.includes(v)) await onNovoValor(v); // valor novo entra na lista (RN-06)
    await onGravar([...atuais, v]);
  }

  return (
    <div className="kanban-painel" role="dialog" aria-label="Colunas da parte" onKeyDown={(e) => e.key === "Escape" && onFechar()}>
      <div className="kanban-painel-topo">
        <strong>Colunas de ◆ {parte.titulo}</strong>
        <button type="button" className="kanban-painel-fechar" aria-label="Fechar" onClick={onFechar}>
          ✕
        </button>
      </div>
      <p className="kanban-painel-dica">"Sem status" fica sempre primeiro. Coluna com cartões não pode sair.</p>
      <ol className="kanban-painel-lista">
        {atuais.map((s, i) => {
          const n = usadas(s);
          return (
            <li key={s}>
              <span className={`etiqueta etiqueta-${corDaEtiqueta(s, listas.status)}`}>{s}</span>
              <span className="kanban-painel-acoes">
                <button type="button" aria-label={`Subir ${s}`} disabled={i === 0} onClick={() => void onGravar(moverColuna(atuais, i, -1))}>
                  ↑
                </button>
                <button
                  type="button"
                  aria-label={`Descer ${s}`}
                  disabled={i === atuais.length - 1}
                  onClick={() => void onGravar(moverColuna(atuais, i, 1))}
                >
                  ↓
                </button>
                <button
                  type="button"
                  aria-label={`Tirar ${s}`}
                  title={n > 0 ? `Tem ${n} ${n === 1 ? "cartão" : "cartões"}; mova antes de tirar` : "Tirar coluna"}
                  disabled={n > 0 || atuais.length === 1}
                  onClick={() => void onGravar(atuais.filter((x) => x !== s))}
                >
                  ✕
                </button>
              </span>
            </li>
          );
        })}
      </ol>
      <div className="kanban-painel-incluir">
        {disponiveis.length > 0 && (
          <select
            className="base-filtro"
            aria-label="Incluir coluna"
            value=""
            onChange={(e) => e.target.value && void incluir(e.target.value)}
          >
            <option value="">Incluir coluna…</option>
            {disponiveis.map((s) => (
              <option key={s} value={s}>
                {s}
              </option>
            ))}
          </select>
        )}
        <form
          className="kanban-painel-novo"
          onSubmit={(e) => {
            e.preventDefault();
            void incluir(novo).then(() => setNovo(""));
          }}
        >
          <input
            className="base-busca"
            placeholder="Coluna nova (valor de status)"
            aria-label="Nome da coluna nova"
            value={novo}
            onChange={(e) => setNovo(e.target.value)}
          />
          <button type="submit" className="botao" disabled={!novo.trim()}>
            Criar
          </button>
        </form>
      </div>
      {parte.colunas?.length ? (
        <button type="button" className="botao kanban-painel-padrao" onClick={() => void onGravar(null)}>
          Voltar ao padrão (todos os status, na ordem da lista)
        </button>
      ) : (
        <p className="kanban-painel-dica">Padrão: todos os valores de status, na ordem da lista.</p>
      )}
    </div>
  );
}
