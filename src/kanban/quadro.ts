// Regras do Kanban da parte (kanban-da-parte RF-02, RF-03, RF-08), sem tela, para testar.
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

export interface ParteNaArvore {
  parte: Pagina;
  /** Da parte de cima até a própria parte (parte-aninhada RF-05, RF-06). */
  caminho: Pagina[];
}

/**
 * Partes do projeto em ordem de árvore (parte-aninhada RF-05): cada subparte logo abaixo da parte
 * de cima, irmãs em ordem de título. Parte cujo `pai` não é outra parte do projeto fica na raiz;
 * um ciclo nos arquivos não trava a lista, e nenhuma parte some.
 */
export function partesEmArvore(paginas: Pagina[], projeto: string): ParteNaArvore[] {
  const partes = partesDoProjeto(paginas, projeto);
  const ids = new Set(partes.map((p) => p.id));
  const filhas = (id: string) => partes.filter((p) => p.pai === id && p.id !== id);
  const saida: ParteNaArvore[] = [];
  const vistas = new Set<string>();
  const visitar = (parte: Pagina, acima: Pagina[]) => {
    if (vistas.has(parte.id)) return;
    vistas.add(parte.id);
    const caminho = [...acima, parte];
    saida.push({ parte, caminho });
    for (const f of filhas(parte.id)) visitar(f, caminho);
  };
  for (const p of partes) if (!p.pai || !ids.has(p.pai) || p.pai === p.id) visitar(p, []);
  for (const p of partes) visitar(p, []); // sobras de um ciclo
  return saida;
}

/** Nome da parte com o caminho, para o seletor: "Montagem › Cortar cenas". */
export function nomeComCaminho(caminho: Pagina[]): string {
  return caminho.map((p) => p.titulo).join(" › ");
}

/** Cartões da parte: as páginas cujo `pai` é a parte (RF-02), em ordem de título. */
export function cartoesDaParte(paginas: Pagina[], parte: Pagina): Pagina[] {
  return paginas
    .filter((p) => p.pai === parte.id && p.id !== parte.id)
    .sort((a, b) => a.titulo.localeCompare(b.titulo, "pt-BR"));
}

/** Colunas escolhidas pela parte (`colunas: [...]`, AD-051) ou, sem o campo, a lista de status. */
export function colunasDaParte(parte: Pagina, listas: Listas): string[] {
  return parte.colunas?.length ? parte.colunas : listas.status;
}

/**
 * Colunas do quadro (AD-048, AD-051): "Sem status", depois as colunas da parte, e por fim os
 * status usados nos cartões que não estão entre elas, para nenhum cartão sumir (RN-03, RN-05).
 */
export function colunasDoQuadro(cartoes: Pagina[], colunas: string[]): ColunaDoQuadro[] {
  const fora = [...new Set(cartoes.map((c) => c.status).filter((s): s is string => !!s && !colunas.includes(s)))];
  return [SEM_STATUS, ...colunas, ...fora].map((status) => ({
    status,
    cartoes: cartoes.filter((c) => (c.status ?? SEM_STATUS) === status),
  }));
}

/** Move a coluna `i` uma posição para cima (`-1`) ou para baixo (`1`). */
export function moverColuna(colunas: string[], i: number, passo: -1 | 1): string[] {
  const j = i + passo;
  if (j < 0 || j >= colunas.length) return colunas;
  const nova = [...colunas];
  [nova[i], nova[j]] = [nova[j], nova[i]];
  return nova;
}
