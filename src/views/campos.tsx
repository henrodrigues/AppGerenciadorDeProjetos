// Campos de edição de propriedades, usados no painel da página e nas células da base de dados.
// Toda mudança vai direto para o arquivo da página (AD-002, RN-04) e o workspace é relido.
import { useState } from "react";
import { invoke } from "@tauri-apps/api/core";
import type { Listas, Pagina } from "../types";

/** Ações de edição de uma página, com a mensagem do último erro. */
export function useEdicao(raiz: string, listas: Listas, onMudou: () => Promise<void>) {
  const [erro, setErro] = useState<string | null>(null);

  async function executar(acao: () => Promise<unknown>) {
    try {
      await acao();
      setErro(null);
    } catch (e) {
      setErro(String(e));
    }
    await onMudou();
  }

  return {
    erro,
    gravar: (pagina: Pagina, campo: string, valor: string | string[] | null) =>
      executar(() => invoke("gravar_propriedade", { raiz, caminho: pagina.caminho, campo, valor })),
    /** Valor fora da lista entra na lista antes de ir para a página (AD-010, AD-039). */
    gravarDaLista: (pagina: Pagina, campo: "status" | "prioridade", valor: string) =>
      executar(async () => {
        const v = valor.trim();
        if (v && !listas[campo].includes(v)) await invoke("incluir_valor", { raiz, campo, valor: v });
        await invoke("gravar_propriedade", { raiz, caminho: pagina.caminho, campo, valor: v || null });
      }),
    /** Trocar o título renomeia o arquivo; o id não muda (AD-025). */
    renomear: (pagina: Pagina, titulo: string) =>
      titulo.trim() && titulo !== pagina.titulo
        ? executar(() => invoke("renomear_pagina", { raiz, caminho: pagina.caminho, titulo }))
        : Promise.resolve(),
    /** Tarefa isolada vira parte; o arquivo vai para `partes/` (AD-049). */
    virarParte: (pagina: Pagina) => executar(() => invoke("virar_parte", { raiz, caminho: pagina.caminho })),
  };
}

/** Tags digitadas separadas por vírgula. */
export function lerTags(texto: string): string[] {
  return texto.split(",").map((x) => x.trim()).filter(Boolean);
}

/** Campo de texto que grava ao sair do campo ou com Enter. */
export function Texto({
  valor,
  rotulo,
  dica,
  className,
  autoFocus,
  onGravar,
}: {
  valor: string;
  rotulo: string;
  dica?: string;
  className: string;
  autoFocus?: boolean;
  onGravar: (texto: string) => Promise<void>;
}) {
  return (
    <input
      className={className}
      defaultValue={valor}
      autoFocus={autoFocus}
      onFocus={autoFocus ? (e) => e.currentTarget.select() : undefined}
      aria-label={rotulo}
      placeholder={dica ?? "vazio"}
      onBlur={(e) => void onGravar(e.target.value)}
      onKeyDown={(e) => {
        if (e.key === "Enter") e.currentTarget.blur();
        if (e.key === "Escape") {
          e.currentTarget.value = valor;
          e.currentTarget.blur();
        }
      }}
    />
  );
}

/** Status e prioridade: escolhe da lista ou digita um valor novo, que entra na lista (AD-010). */
export function DaLista({
  campo,
  valor,
  opcoes,
  className = "prop-campo",
  onGravar,
}: {
  campo: "status" | "prioridade";
  valor?: string;
  opcoes: string[];
  className?: string;
  onGravar: (campo: "status" | "prioridade", valor: string) => Promise<void>;
}) {
  const [novo, setNovo] = useState(false);
  const NOVO = "\u0000novo";
  if (novo) {
    return (
      <input
        autoFocus
        className="prop-campo"
        aria-label={`Novo valor de ${campo}`}
        placeholder="novo valor; Enter para gravar"
        onBlur={(e) => {
          setNovo(false);
          if (e.target.value.trim()) void onGravar(campo, e.target.value);
        }}
        onKeyDown={(e) => {
          if (e.key === "Enter") e.currentTarget.blur();
          if (e.key === "Escape") {
            e.currentTarget.value = "";
            e.currentTarget.blur();
          }
        }}
      />
    );
  }
  // Valor vindo de fora do app ainda fora da lista aparece mesmo assim (AD-039).
  const todas = valor && !opcoes.includes(valor) ? [...opcoes, valor] : opcoes;
  return (
    <select
      className={className}
      aria-label={campo}
      value={valor ?? ""}
      onChange={(e) => (e.target.value === NOVO ? setNovo(true) : void onGravar(campo, e.target.value))}
    >
      <option value="">—</option>
      {todas.map((o) => (
        <option key={o} value={o}>
          {o}
        </option>
      ))}
      <option value={NOVO}>+ Novo valor…</option>
    </select>
  );
}

/**
 * Tipo da página. Numa tarefa que pode virar parte (`podeVirarParte`), vira um botão que oferece
 * "virar parte", com confirmação, porque parte não volta a ser tarefa (`marcar-parte-tarefa`
 * RF-01 a RF-03, RN-01; `parte-aninhada` RF-01, RF-02).
 */
export function TipoDaPagina({
  pagina,
  rotulo,
  className,
  podeMudar,
  onVirarParte,
}: {
  pagina: Pagina;
  rotulo: string;
  className: string;
  /** A tarefa pode virar parte (ver `podeVirarParte`). */
  podeMudar: boolean;
  onVirarParte: () => Promise<void>;
}) {
  const [confirmando, setConfirmando] = useState(false);
  if (!podeMudar) {
    const dica = pagina.tipo === "parte" ? "Parte não volta a ser tarefa" : undefined;
    return (
      <span className={className} title={dica}>
        {rotulo}
      </span>
    );
  }
  return (
    <span className="tipo-mudar">
      <button
        type="button"
        className={`${className} tipo-botao`}
        title="Transformar em parte"
        aria-expanded={confirmando}
        onClick={() => setConfirmando((v) => !v)}
      >
        {rotulo} ▾
      </button>
      {confirmando && (
        <div
          className="tipo-confirmar"
          role="dialog"
          aria-label="Transformar em parte"
          onKeyDown={(e) => e.key === "Escape" && setConfirmando(false)}
        >
          <p>
            <strong>Transformar em parte?</strong> O arquivo vai para <code>partes/</code> e a página não volta a ser
            tarefa.
          </p>
          <div className="tipo-acoes">
            <button
              type="button"
              className="botao botao-principal"
              autoFocus
              onClick={() => {
                setConfirmando(false);
                void onVirarParte();
              }}
            >
              ◆ Virar parte
            </button>
            <button type="button" className="botao" onClick={() => setConfirmando(false)}>
              Cancelar
            </button>
          </div>
        </div>
      )}
    </span>
  );
}
