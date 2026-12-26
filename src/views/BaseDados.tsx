// Tela Base de dados (base-de-dados RF-01 a RF-09): grade das partes e tarefas isoladas de um
// projeto, escolhido no seletor (AD-047). As células gravam direto no arquivo da página (RN-03),
// com as mesmas regras do painel de propriedades. Filtros, ordem e busca ficam só na tela (RN-04).
import { useEffect, useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { hoje } from "../datas";
import type { Listas, Pagina } from "../types";
import {
  COLUNAS_FILTRAVEIS,
  ROTULOS,
  SEM_VALOR,
  buscar,
  colunasDaBase,
  corDaEtiqueta,
  eTarefaIsolada,
  filtrar,
  linhasDaBase,
  opcoesDoFiltro,
  ordenar,
  projetos,
  type Coluna,
  type ColunaFiltravel,
  type ColunaOrdenavel,
  type Filtros,
  type Ordem,
} from "../base/grade";
import { DaLista, Texto, TipoDaPagina, lerTags, useEdicao } from "./campos";

interface Props {
  raiz: string;
  paginas: Pagina[];
  listas: Listas;
  /** Projeto escolhido (id da primária), guardado pelo App entre as abas. */
  projeto: string | null;
  onEscolherProjeto: (id: string) => void;
  /** Abre a página na aba Página (RF-08). */
  onAbrir: (id: string) => void;
  /** Abre o Kanban da parte (AD-050). */
  onAbrirKanban: (id: string) => void;
  onMudou: () => Promise<void>;
}

const TIPOS: Record<Pagina["tipo"], string> = { primaria: "Projeto", parte: "Parte", tarefa: "Tarefa" };

export default function BaseDados({
  raiz,
  paginas,
  listas,
  projeto,
  onEscolherProjeto,
  onAbrir,
  onAbrirKanban,
  onMudou,
}: Props) {
  const lista = projetos(paginas);
  const primaria = lista.find((p) => p.id === projeto) ?? lista[0];
  const edicao = useEdicao(raiz, listas, onMudou);
  const [escolhendo, setEscolhendo] = useState(false);
  /** Caminho da linha recém-criada, para o título dela já vir em edição. */
  const [nova, setNova] = useState<string | null>(null);
  const [erroNova, setErroNova] = useState<string | null>(null);
  const [busca, setBusca] = useState("");
  const [filtros, setFiltros] = useState<Filtros>({});
  const [ordem, setOrdem] = useState<Ordem | null>(null);

  // trocar de projeto começa sem filtro, busca nem ordem
  const idProjeto = primaria?.id;
  useEffect(() => {
    setBusca("");
    setFiltros({});
    setOrdem(null);
  }, [idProjeto]);

  if (!primaria) {
    return (
      <section className="vazio">
        <h1>Base de dados</h1>
        <p>Nenhum projeto ainda. Use "Criar novo" para criar o primeiro.</p>
      </section>
    );
  }

  const todas = linhasDaBase(paginas, primaria);
  const colunas = colunasDaBase(primaria);
  const filtraveis = COLUNAS_FILTRAVEIS.filter((c) => colunas.includes(c));
  // a linha recém-criada aparece mesmo que não passe nos filtros, para receber o nome
  const visiveis = new Set(buscar(filtrar(todas, filtros), busca).map((p) => p.id));
  const filtradas = todas.filter((p) => visiveis.has(p.id) || p.caminho === nova);
  const linhas = ordem ? ordenar(filtradas, ordem, listas) : filtradas;
  const reduzida = busca.trim() !== "" || Object.keys(filtros).length > 0;

  function escolherFiltro(coluna: ColunaFiltravel, valor: string | null) {
    setFiltros(({ [coluna]: _, ...resto }) => (valor === null ? resto : { ...resto, [coluna]: valor }));
  }

  /** Clique no cabeçalho: crescente, depois decrescente, depois a ordem padrão (RF-05). */
  function alternarOrdem(coluna: ColunaOrdenavel) {
    setOrdem((o) =>
      o?.coluna !== coluna ? { coluna, crescente: true } : o.crescente ? { coluna, crescente: false } : null,
    );
  }

  function cabecalho(coluna: ColunaOrdenavel, rotulo: string, className?: string) {
    const ativa = ordem?.coluna === coluna;
    return (
      <th key={coluna} className={className} aria-sort={ativa ? (ordem!.crescente ? "ascending" : "descending") : "none"}>
        <button type="button" className="base-ordenar" title="Ordenar" onClick={() => alternarOrdem(coluna)}>
          {rotulo}
          <span className={`base-seta${ativa ? " base-seta-ativa" : ""}`}>{ativa ? (ordem!.crescente ? "▲" : "▼") : "↕"}</span>
        </button>
      </th>
    );
  }

  /** Nova linha: tarefa em tarefas/ ou parte em partes/, ligada à primária (RF-07, AD-046). */
  async function criarLinha(tipo: "tarefa" | "parte") {
    setEscolhendo(false);
    try {
      const caminho = await invoke<string>("criar_pagina", { raiz, primaria: primaria!.caminho, tipo, criado: hoje() });
      setErroNova(null);
      setNova(caminho);
    } catch (e) {
      setErroNova(String(e));
    }
    await onMudou(); // aparece na hora, sem esperar a vigia
  }
  return (
    <section className="base">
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
        <button type="button" className="botao" onClick={() => onAbrir(primaria.id)}>
          Abrir página do projeto
        </button>
        <div className="base-nova">
          <button
            type="button"
            className="botao botao-principal"
            aria-expanded={escolhendo}
            onClick={() => setEscolhendo((v) => !v)}
          >
            + Nova linha
          </button>
          {escolhendo && (
            <div className="base-nova-menu" role="menu" aria-label="Tipo da nova linha">
              <button type="button" role="menuitem" onClick={() => void criarLinha("tarefa")}>
                Tarefa
                <small>em tarefas/</small>
              </button>
              <button type="button" role="menuitem" onClick={() => void criarLinha("parte")}>
                ◆ Parte
                <small>em partes/</small>
              </button>
            </div>
          )}
        </div>
        <span className="base-contagem">
          {reduzida ? `${linhas.length} de ${todas.length}` : todas.length} {todas.length === 1 ? "linha" : "linhas"}
        </span>
      </header>
      <div className="base-filtros">
        <input
          type="search"
          className="base-busca"
          placeholder="Buscar no título e nas propriedades"
          aria-label="Buscar"
          value={busca}
          onChange={(e) => setBusca(e.target.value)}
        />
        {filtraveis.map((c) => (
          <select
            key={c}
            className={`base-filtro${filtros[c] !== undefined ? " base-filtro-ativo" : ""}`}
            aria-label={`Filtrar por ${ROTULOS[c]}`}
            value={filtros[c] === undefined ? "*" : `=${filtros[c]}`}
            onChange={(e) => escolherFiltro(c, e.target.value === "*" ? null : e.target.value.slice(1))}
          >
            <option value="*">{ROTULOS[c]}: todos</option>
            {opcoesDoFiltro(c, todas, listas).map((v) => (
              <option key={v} value={`=${v}`}>
                {v}
              </option>
            ))}
            <option value={`=${SEM_VALOR}`}>(sem valor)</option>
          </select>
        ))}
        {reduzida && (
          <button
            type="button"
            className="botao"
            onClick={() => {
              setBusca("");
              setFiltros({});
            }}
          >
            Limpar
          </button>
        )}
      </div>
      {(erroNova ?? edicao.erro) && <p className="criar-erro topo-erro">{erroNova ?? edicao.erro}</p>}

      <div className="base-rolagem">
        <table className="base-grade">
          <thead>
            <tr>
              {cabecalho("titulo", "Título", "base-col-titulo")}
              {cabecalho("tipo", "Tipo", "base-col-tipo")}
              {colunas.map((c) => cabecalho(c, ROTULOS[c]))}
            </tr>
          </thead>
          <tbody>
            {linhas.map((p) => (
              <tr key={p.id}>
                <td className="base-col-titulo">
                  <div className="base-titulo">
                    <button
                      type="button"
                      className="base-abrir"
                      title="Abrir a página"
                      aria-label={`Abrir ${p.titulo}`}
                      onClick={() => onAbrir(p.id)}
                    >
                      {p.tipo === "parte" ? "◆" : "↗"}
                    </button>
                    <Texto
                      key={`titulo:${p.titulo}`}
                      className="base-campo"
                      valor={p.titulo}
                      rotulo="Título"
                      autoFocus={p.caminho === nova}
                      onGravar={(t) => {
                        if (p.caminho === nova) setNova(null);
                        return edicao.renomear(p, t);
                      }}
                    />
                    {p.tipo === "parte" && (
                      <button
                        type="button"
                        className="base-kanban"
                        title="Abrir o Kanban desta parte"
                        onClick={() => onAbrirKanban(p.id)}
                      >
                        Abrir Kanban
                      </button>
                    )}
                  </div>
                </td>
                {/* só tarefa isolada muda de tipo, e só para parte (AD-049); id não aparece (AD-004) */}
                <td className="base-col-tipo">
                  <TipoDaPagina
                    pagina={p}
                    rotulo={TIPOS[p.tipo]}
                    className="base-fixa"
                    podeMudar={eTarefaIsolada(p)}
                    onVirarParte={() => edicao.virarParte(p)}
                  />
                </td>
                {colunas.map((c) => (
                  <td key={c}>
                    <Celula coluna={c} pagina={p} listas={listas} edicao={edicao} />
                  </td>
                ))}
              </tr>
            ))}
          </tbody>
        </table>
        {todas.length === 0 && <p className="base-vazia">Este projeto ainda não tem partes nem tarefas.</p>}
        {todas.length > 0 && linhas.length === 0 && (
          <p className="base-vazia">Nenhuma linha com esses filtros ou essa busca.</p>
        )}
      </div>
    </section>
  );
}

function Celula({
  coluna,
  pagina,
  listas,
  edicao,
}: {
  coluna: Coluna;
  pagina: Pagina;
  listas: Listas;
  edicao: ReturnType<typeof useEdicao>;
}) {
  const [editando, setEditando] = useState(false);

  switch (coluna) {
    case "status":
    case "prioridade": {
      const valor = pagina[coluna];
      const cor = valor ? ` etiqueta etiqueta-${corDaEtiqueta(valor, listas[coluna])}` : "";
      return (
        <DaLista
          campo={coluna}
          valor={valor}
          opcoes={listas[coluna]}
          className={`base-campo base-selecao${cor}`}
          onGravar={(campo, v) => edicao.gravarDaLista(pagina, campo, v)}
        />
      );
    }
    case "prazo":
      return (
        <input
          key={`prazo:${pagina.prazo ?? ""}`}
          type="date"
          className="base-campo"
          defaultValue={pagina.prazo ?? ""}
          aria-label="Prazo"
          onBlur={(e) => e.target.value !== (pagina.prazo ?? "") && void edicao.gravar(pagina, "prazo", e.target.value || null)}
        />
      );
    case "tags":
      if (editando) {
        return (
          <Texto
            className="base-campo"
            valor={pagina.tags.join(", ")}
            rotulo="Tags"
            dica="separe com vírgulas"
            autoFocus
            onGravar={async (t) => {
              setEditando(false);
              if (t !== pagina.tags.join(", ")) await edicao.gravar(pagina, "tags", lerTags(t));
            }}
          />
        );
      }
      return (
        <button type="button" className="base-tags" title="Editar tags" onClick={() => setEditando(true)}>
          {pagina.tags.length === 0 && <span className="base-vazio">—</span>}
          {pagina.tags.map((t) => (
            <span key={t} className={`etiqueta etiqueta-${corDaEtiqueta(t)}`}>
              {t}
            </span>
          ))}
        </button>
      );
    case "criado":
      return <span className="base-fixa">{pagina.criado ?? "—"}</span>;
  }
}
