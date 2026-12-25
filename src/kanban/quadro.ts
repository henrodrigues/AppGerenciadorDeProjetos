// Regras do Kanban da parte (kanban-da-parte RF-02, RF-03), sem tela, para testar.
import type { Listas, Pagina } from "../types";

/** Coluna dos cartões sem `status` (RF-03). */
export const SEM_STATUS = "";

export interface ColunaDoQuadro {
  /** Valor de `status` da coluna; `SEM_STATUS` para os cartões sem valor. */
  status: string;
  cartoes: Pagina[];
}

/** Partes de um projeto, em ordem de título (para o seletor, AD-050). */
export function partesDoProjeto(paginas: Pagina[], projeto: string): Pagina[] {
  return paginas
    .filter((p) => p.tipo === "parte" && p.projeto === projeto)
    .sort((a, b) => a.titulo.localeCompare(b.titulo, "pt-BR"));
}

/** Cartões da parte: as páginas cujo `pai` é a parte (RF-02), em ordem de título. */
export function cartoesDaParte(paginas: Pagina[], parte: Pagina): Pagina[] {
  return paginas
    .filter((p) => p.pai === parte.id && p.id !== parte.id)
    .sort((a, b) => a.titulo.localeCompare(b.titulo, "pt-BR"));
}

/**
 * Colunas do quadro (AD-048): "Sem status", depois os valores da lista de status na ordem da
 * lista, e por fim valores usados nos cartões que ainda não estão na lista (RN-03).
 */
export function colunasDoQuadro(cartoes: Pagina[], listas: Listas): ColunaDoQuadro[] {
  const fora = [...new Set(cartoes.map((c) => c.status).filter((s): s is string => !!s && !listas.status.includes(s)))];
  return [SEM_STATUS, ...listas.status, ...fora].map((status) => ({
    status,
    cartoes: cartoes.filter((c) => (c.status ?? SEM_STATUS) === status),
  }));
}
