// Tela Base de dados (base-de-dados RF-01 a RF-03, RF-08, RF-09): grade das partes e tarefas
// isoladas de um projeto, escolhido no seletor (AD-047). As células gravam direto no arquivo
// da página (RN-03), com as mesmas regras do painel de propriedades.
import { useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import { hoje } from "../datas";
import type { Listas, Pagina } from "../types";
import { ROTULOS, colunasDaBase, corDaEtiqueta, linhasDaBase, projetos, type Coluna } from "../base/grade";
import { DaLista, Texto, lerTags, useEdicao } from "./campos";

interface Props {
  raiz: string;
  paginas: Pagina[];
  listas: Listas;
  /** Projeto escolhido (id da primária), guardado pelo App entre as abas. */
  projeto: string | null;
  onEscolherProjeto: (id: string) => void;
  /** Abre a página na aba Página (RF-08). */
  onAbrir: (id: string) => void;
  onMudou: () => Promise<void>;
}

const TIPOS: Record<Pagina["tipo"], string> = { primaria: "Projeto", parte: "Parte", tarefa: "Tarefa" };

export default function BaseDados({ raiz, paginas, listas, projeto, onEscolherProjeto, onAbrir, onMudou }: Props) {
  const lista = projetos(paginas);
  const primaria = lista.find((p) => p.id === projeto) ?? lista[0];
  const edicao = useEdicao(raiz, listas, onMudou);
  const [escolhendo, setEscolhendo] = useState(false);
  /** Caminho da linha recém-criada, para o título dela já vir em edição. */
  const [nova, setNova] = useState<string | null>(null);
  const [erroNova, setErroNova] = useState<string | null>(null);

  if (!primaria) {
    return (
      <section className="vazio">
        <h1>Base de dados</h1>
        <p>Nenhum projeto ainda. Use "Criar novo" para criar o primeiro.</p>
      </section>
    );
  }

  const linhas = linhasDaBase(paginas, primaria);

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
  const colunas = colunasDaBase(primaria);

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
          {linhas.length} {linhas.length === 1 ? "linha" : "linhas"}
        </span>
      </header>
      {(erroNova ?? edicao.erro) && <p className="criar-erro topo-erro">{erroNova ?? edicao.erro}</p>}

      <div className="base-rolagem">
        <table className="base-grade">
          <thead>
            <tr>
              <th className="base-col-titulo">Título</th>
              <th className="base-col-tipo">Tipo</th>
              {colunas.map((c) => (
                <th key={c}>{ROTULOS[c]}</th>
              ))}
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
                  </div>
                </td>
                {/* tipo travado até o M2 (AD-046); id não aparece nem se edita (AD-004) */}
                <td className="base-col-tipo base-fixa" title="O tipo só poderá mudar no M2">
                  {TIPOS[p.tipo]}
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
        {linhas.length === 0 && <p className="base-vazia">Este projeto ainda não tem partes nem tarefas.</p>}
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
