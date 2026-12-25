// Regras da grade da base de dados (base-de-dados RF-01 a RF-03), sem tela, para testar.
import type { Pagina } from "../types";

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
