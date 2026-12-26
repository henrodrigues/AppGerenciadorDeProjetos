// Testes das regras do Kanban da parte (kanban-da-parte CA-01, CA-02, CA-08, CA-09, CA-11).
import { describe, expect, test } from "vitest";
import type { Listas, Pagina } from "../types";
import {
  cartoesDaParte,
  colunasDaParte,
  colunasDoQuadro,
  moverColuna,
  nomeComCaminho,
  partesDoProjeto,
  partesEmArvore,
} from "./quadro";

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
    const colunas = colunasDoQuadro(cartoesDaParte(paginas, montagem), colunasDaParte(montagem, listas));
    expect(colunas.map((c) => c.status)).toEqual(["", "A fazer", "Em andamento", "Feito"]);
    expect(colunas.map((c) => titulos(c.cartoes))).toEqual([["Baixar arquivos"], ["Cortar cenas"], ["Ajustar cor"], []]);
  });

  test("CA-08: status fora da lista ganha coluna no fim", () => {
    const cartoes = [...cartoesDaParte(paginas, montagem), pg("z", "Pausada", "tarefa", "M", { status: "Pausado" })];
    const colunas = colunasDoQuadro(cartoes, listas.status);
    expect(colunas.map((c) => c.status)).toEqual(["", "A fazer", "Em andamento", "Feito", "Pausado"]);
    expect(titulos(colunas[4].cartoes)).toEqual(["Pausada"]);
  });

  test("CA-09: a parte escolhe e ordena suas colunas; sem o campo, vale a lista", () => {
    const personalizada = { ...montagem, colunas: ["A fazer", "Feito", "Em andamento"] };
    expect(colunasDaParte(personalizada, listas)).toEqual(["A fazer", "Feito", "Em andamento"]);
    expect(colunasDaParte({ ...montagem, colunas: [] }, listas)).toEqual(listas.status);
    expect(colunasDoQuadro([], colunasDaParte(personalizada, listas)).map((c) => c.status)).toEqual([
      "",
      "A fazer",
      "Feito",
      "Em andamento",
    ]);
  });

  test("CA-11: status fora das colunas da parte aparece no fim, com o cartão", () => {
    const cartoes = cartoesDaParte(paginas, montagem); // Ajustar cor está "Em andamento"
    const colunas = colunasDoQuadro(cartoes, ["A fazer"]);
    expect(colunas.map((c) => c.status)).toEqual(["", "A fazer", "Em andamento"]);
    expect(titulos(colunas[2].cartoes)).toEqual(["Ajustar cor"]);
  });

  test("mover coluna para cima e para baixo, sem sair dos limites", () => {
    expect(moverColuna(["a", "b", "c"], 2, -1)).toEqual(["a", "c", "b"]);
    expect(moverColuna(["a", "b", "c"], 0, -1)).toEqual(["a", "b", "c"]);
    expect(moverColuna(["a", "b", "c"], 2, 1)).toEqual(["a", "b", "c"]);
  });

  test("partes do projeto, em ordem de título", () => {
    expect(titulos(partesDoProjeto(paginas, "P"))).toEqual(["Montagem", "Trilha"]);
  });
});

describe("partes aninhadas (parte-aninhada CA-05, CA-06)", () => {
  const aninhadas = [
    ...paginas,
    pg("cc", "Cortar cenas", "parte", "M"),
    pg("c1", "Corte 1", "parte", "cc"),
    pg("aj", "Ajustar cor", "parte", "M"),
  ];

  test("CA-05: seletor em ordem de árvore, com o caminho no nome", () => {
    const nomes = partesEmArvore(aninhadas, "P").map((n) => nomeComCaminho(n.caminho));
    expect(nomes).toEqual([
      "Montagem",
      "Montagem › Ajustar cor",
      "Montagem › Cortar cenas",
      "Montagem › Cortar cenas › Corte 1",
      "Trilha",
    ]);
  });

  test("CA-06: o caminho de uma subparte leva às partes de cima", () => {
    const corte = partesEmArvore(aninhadas, "P").find((n) => n.parte.id === "c1")!;
    expect(corte.caminho.map((p) => p.id)).toEqual(["M", "cc", "c1"]);
  });

  test("ciclo ou pai inexistente não somem nem travam a lista", () => {
    const estranhas = [pg("x", "X", "parte", "y"), pg("y", "Y", "parte", "x"), pg("z", "Z", "parte", "sumiu")];
    const ids = partesEmArvore(estranhas, "P").map((n) => n.parte.id);
    expect([...ids].sort()).toEqual(["x", "y", "z"]);
  });
});
