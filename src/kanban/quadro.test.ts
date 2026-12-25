// Testes das regras do Kanban da parte (kanban-da-parte CA-01, CA-02, CA-08).
import { describe, expect, test } from "vitest";
import type { Listas, Pagina } from "../types";
import { cartoesDaParte, colunasDoQuadro, partesDoProjeto } from "./quadro";

const pg = (id: string, titulo: string, tipo: Pagina["tipo"], pai?: string, extra: Partial<Pagina> = {}): Pagina => ({
  id,
  titulo,
  tipo,
  pai,
  projeto: tipo === "primaria" ? id : "P",
  tags: [],
  caminho: `projetos/P/${titulo}.md`,
  ...extra,
});

const listas: Listas = { status: ["A fazer", "Em andamento", "Feito"], prioridade: ["Alta"] };
const montagem = pg("M", "Montagem", "parte", "P");
const paginas = [
  pg("P", "Projeto", "primaria"),
  montagem,
  pg("T", "Trilha", "parte", "P"),
  pg("c", "Cortar cenas", "tarefa", "M", { status: "A fazer" }),
  pg("a", "Ajustar cor", "tarefa", "M", { status: "Em andamento" }),
  pg("b", "Baixar arquivos", "tarefa", "M"),
  pg("i", "Isolada", "tarefa", "P", { status: "A fazer" }),
  pg("o", "Outro projeto", "parte", "Q", { projeto: "Q" }),
];
const titulos = (ps: Pagina[]) => ps.map((p) => p.titulo);

describe("Kanban da parte", () => {
  test("CA-01: cartões são as páginas cujo pai é a parte", () => {
    expect(titulos(cartoesDaParte(paginas, montagem))).toEqual(["Ajustar cor", "Baixar arquivos", "Cortar cenas"]);
  });

  test("CA-02: Sem status e depois a lista de status, cada cartão na sua coluna", () => {
    const colunas = colunasDoQuadro(cartoesDaParte(paginas, montagem), listas);
    expect(colunas.map((c) => c.status)).toEqual(["", "A fazer", "Em andamento", "Feito"]);
    expect(colunas.map((c) => titulos(c.cartoes))).toEqual([["Baixar arquivos"], ["Cortar cenas"], ["Ajustar cor"], []]);
  });

  test("CA-08: status fora da lista ganha coluna no fim", () => {
    const cartoes = [...cartoesDaParte(paginas, montagem), pg("z", "Pausada", "tarefa", "M", { status: "Pausado" })];
    const colunas = colunasDoQuadro(cartoes, listas);
    expect(colunas.map((c) => c.status)).toEqual(["", "A fazer", "Em andamento", "Feito", "Pausado"]);
    expect(titulos(colunas[4].cartoes)).toEqual(["Pausada"]);
  });

  test("partes do projeto, em ordem de título", () => {
    expect(titulos(partesDoProjeto(paginas, "P"))).toEqual(["Montagem", "Trilha"]);
  });
});
