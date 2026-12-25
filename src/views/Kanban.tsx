// Tela Kanban (kanban-da-parte RF-01 a RF-05): as tarefas de uma parte em colunas por status
// (AD-048). Projeto e parte vêm dos seletores ou do atalho "Abrir Kanban" (AD-050).
import type { Listas, Pagina } from "../types";
import { corDaEtiqueta, projetos } from "../base/grade";
import { SEM_STATUS, cartoesDaParte, colunasDoQuadro, partesDoProjeto } from "../kanban/quadro";

interface Props {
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
}

export default function Kanban({ paginas, listas, projeto, parte, onEscolherProjeto, onEscolherParte, onAbrir }: Props) {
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

      {!escolhida ? (
        <p className="base-vazia kanban-aviso">
          Este projeto ainda não tem partes. Na Base de dados, crie uma com "+ Nova linha" → Parte ou transforme uma
          tarefa em parte pela coluna Tipo.
        </p>
      ) : (
        <div className="kanban-quadro">
          {colunasDoQuadro(cartoes, listas).map((coluna) => (
            <section key={coluna.status} className="kanban-coluna" aria-label={coluna.status || "Sem status"}>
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
              {coluna.cartoes.map((c) => (
                <Cartao key={c.id} pagina={c} listas={listas} onAbrir={() => onAbrir(c.id)} />
              ))}
            </section>
          ))}
        </div>
      )}
    </section>
  );
}

/** Cartão: título e, como etiquetas, prioridade, prazo e tags (RF-04). Clique abre a página. */
function Cartao({ pagina, listas, onAbrir }: { pagina: Pagina; listas: Listas; onAbrir: () => void }) {
  const temDetalhes = pagina.prioridade || pagina.prazo || pagina.tags.length > 0;
  return (
    <button type="button" className="kanban-cartao" title="Abrir a página" onClick={onAbrir}>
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
    </button>
  );
}
