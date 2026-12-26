// Regras da grade da base de dados (base-de-dados RF-01 a RF-06), sem tela, para testar.
import type { Listas, Pagina } from "../types";

/** Colunas que o painel "Criar novo" oferece (AD-043); usadas quando a primária não diz quais. */
export const COLUNAS_PADRAO = ["status", "prioridade", "prazo", "tags"];
export const COLUNAS_CONHECIDAS = ["status", "prioridade", "prazo", "tags", "criado"] as const;
export type Coluna = (typeof COLUNAS_CONHECIDAS)[number];

export const ROTULOS: Record<Coluna, string> = {
  status: "Status",
  prioridade: "Prioridade",
  prazo: "Prazo",
  tags: "Tags",
  criado: "Criado em",
};

/** Projetos do workspace (páginas primárias), em ordem de título. */
export function projetos(paginas: Pagina[]): Pagina[] {
  return paginas.filter((p) => p.tipo === "primaria").sort((a, b) => a.titulo.localeCompare(b.titulo, "pt-BR"));
}

/** Linhas da base: só as filhas diretas da primária (RN-01), partes primeiro e depois por título. */
export function linhasDaBase(paginas: Pagina[], primaria: Pagina): Pagina[] {
  return paginas
    .filter((p) => p.pai === primaria.id && p.tipo !== "primaria")
    .sort((a, b) =>
      a.tipo === b.tipo ? a.titulo.localeCompare(b.titulo, "pt-BR") : a.tipo === "parte" ? -1 : 1,
    );
}

/** Tarefa isolada: filha direta da primária (AD-049). */
export function eTarefaIsolada(p: Pagina): boolean {
  return p.tipo === "tarefa" && p.pai === p.projeto;
}

/** Tarefa que pode virar parte: isolada (AD-049) ou de uma parte, virando subparte (AD-054). */
export function podeVirarParte(p: Pagina, paginas: Pagina[]): boolean {
  return eTarefaIsolada(p) || (p.tipo === "tarefa" && paginas.some((x) => x.id === p.pai && x.tipo === "parte"));
}

/** Colunas da grade: as escolhidas na criação do projeto (RF-02, AD-043), na ordem do cabeçalho. */
export function colunasDaBase(primaria: Pagina): Coluna[] {
  const escolhidas = primaria.propriedades ?? COLUNAS_PADRAO;
  return escolhidas.filter((c): c is Coluna => (COLUNAS_CONHECIDAS as readonly string[]).includes(c));
}

/** Quantidade de cores das etiquetas (classes `.etiqueta-0` a `.etiqueta-7` no CSS). */
export const CORES = 8;

/**
 * Cor de uma etiqueta (RF-03). Valores de uma lista (status, prioridade) usam a posição na lista,
 * para cores distintas e estáveis; os demais (tags) usam um resumo do texto.
 */
export function corDaEtiqueta(valor: string, lista?: string[]): number {
  const i = lista?.indexOf(valor) ?? -1;
  if (i >= 0) return i % CORES;
  let h = 0;
  for (const c of valor.toLowerCase()) h = (h * 31 + c.codePointAt(0)!) >>> 0;
  return h % CORES;
}

// --- Filtrar, ordenar e buscar (RF-04 a RF-06). Só mudam o que a grade mostra, nunca os arquivos (RN-04).

/** Colunas que aceitam filtro por valor (RF-04). */
export const COLUNAS_FILTRAVEIS = ["status", "prioridade", "tags"] as const;
export type ColunaFiltravel = (typeof COLUNAS_FILTRAVEIS)[number];
/** Valor escolhido em cada filtro; coluna ausente = sem filtro. */
export type Filtros = Partial<Record<ColunaFiltravel, string>>;
/** Valor de filtro que pega as linhas sem valor na coluna. */
export const SEM_VALOR = "";

/** Linhas que passam em todos os filtros (RF-04). */
export function filtrar(linhas: Pagina[], filtros: Filtros): Pagina[] {
  const ativos = Object.entries(filtros) as [ColunaFiltravel, string][];
  return linhas.filter((p) =>
    ativos.every(([coluna, valor]) => {
      if (coluna === "tags") return valor === SEM_VALOR ? p.tags.length === 0 : p.tags.includes(valor);
      return (p[coluna] ?? SEM_VALOR) === valor;
    }),
  );
}

/** Valores que o filtro de uma coluna oferece: os da lista e os que aparecem nas linhas. */
export function opcoesDoFiltro(coluna: ColunaFiltravel, linhas: Pagina[], listas: Listas): string[] {
  const usados = linhas.flatMap((p) => (coluna === "tags" ? p.tags : p[coluna] ? [p[coluna]!] : []));
  if (coluna === "tags") return [...new Set(usados)].sort((a, b) => a.localeCompare(b, "pt-BR"));
  const lista = listas[coluna];
  return [...lista, ...[...new Set(usados)].filter((v) => !lista.includes(v))];
}

/** Texto sem acentos e em minúsculas, para a busca não depender deles. */
function simples(texto: string): string {
  return texto.normalize("NFD").replace(/\p{M}/gu, "").toLowerCase();
}

/** Linhas cujo título ou valor de propriedade contém o texto (RF-06, AD-028). O corpo não conta. */
export function buscar(linhas: Pagina[], texto: string): Pagina[] {
  const alvo = simples(texto.trim());
  if (!alvo) return linhas;
  return linhas.filter((p) =>
    [p.titulo, p.status, p.prioridade, p.prazo, p.criado, ...p.tags].some((v) => v && simples(v).includes(alvo)),
  );
}

export type ColunaOrdenavel = "titulo" | "tipo" | Coluna;
export interface Ordem {
  coluna: ColunaOrdenavel;
  crescente: boolean;
}

/**
 * Chave de comparação: [posição, texto]. Status e prioridade seguem a ordem da lista (valores
 * fora dela vêm depois, por texto); as demais colunas comparam só o texto. Vazio = undefined.
 */
function chave(p: Pagina, coluna: ColunaOrdenavel, listas: Listas): [number, string] | undefined {
  switch (coluna) {
    case "titulo":
      return [0, p.titulo];
    case "tipo":
      return [p.tipo === "parte" ? 0 : 1, ""];
    case "status":
    case "prioridade": {
      const v = p[coluna];
      if (!v) return undefined;
      const i = listas[coluna].indexOf(v);
      return [i >= 0 ? i : listas[coluna].length, v];
    }
    case "tags":
      return p.tags.length ? [0, p.tags.join(", ")] : undefined;
    default:
      return p[coluna] ? [0, p[coluna]!] : undefined; // prazo e criado: AAAA-MM-DD ordena como texto
  }
}

/** Linhas ordenadas por uma coluna (RF-05). Linhas sem valor ficam sempre no fim; empate mantém a ordem. */
export function ordenar(linhas: Pagina[], ordem: Ordem, listas: Listas): Pagina[] {
  const sinal = ordem.crescente ? 1 : -1;
  return [...linhas].sort((a, b) => {
    const x = chave(a, ordem.coluna, listas);
    const y = chave(b, ordem.coluna, listas);
    if (!x || !y) return x === y ? 0 : x ? -1 : 1;
    return sinal * (x[0] - y[0] || x[1].localeCompare(y[1], "pt-BR"));
  });
}
