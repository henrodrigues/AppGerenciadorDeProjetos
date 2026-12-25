// Testes das regras da grade (base-de-dados CA-01 a CA-03).
import { describe, expect, test } from "vitest";
import type { Pagina } from "../types";
import { colunasDaBase, corDaEtiqueta, linhasDaBase, projetos } from "./grade";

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

describe("Grade da base de dados", () => {
  test("CA-01: só as filhas diretas da primária, partes primeiro", () => {
    const primaria = pg("P", "Projeto", "primaria");
    const paginas = [
      primaria,
      pg("a", "Parte B", "parte", "P"),
      pg("b", "Parte A", "parte", "P"),
      pg("c", "Tarefa 3", "tarefa", "P"),
      pg("d", "Tarefa 1", "tarefa", "P"),
      pg("e", "Tarefa 2", "tarefa", "P"),
      ...["w", "x", "y", "z"].map((id) => pg(id, `Dentro ${id}`, "tarefa", "a")),
      pg("o", "Outro projeto", "tarefa", "Q", { projeto: "Q" }),
    ];
    expect(linhasDaBase(paginas, primaria).map((p) => p.titulo)).toEqual([
      "Parte A",
      "Parte B",
      "Tarefa 1",
      "Tarefa 2",
      "Tarefa 3",
    ]);
  });

  test("CA-02: colunas escolhidas na criação, na ordem do cabeçalho", () => {
    expect(colunasDaBase(pg("P", "P", "primaria", undefined, { propriedades: ["prazo", "status", "criado"] }))).toEqual([
      "prazo",
      "status",
      "criado",
    ]);
    expect(colunasDaBase(pg("P", "P", "primaria"))).toEqual(["status", "prioridade", "prazo", "tags"]);
    expect(colunasDaBase(pg("P", "P", "primaria", undefined, { propriedades: ["status", "inventada"] }))).toEqual([
      "status",
    ]);
  });

  test("CA-03: etiquetas têm cor estável; valores da lista ganham cores distintas", () => {
    const lista = ["Alta", "Média", "Baixa"];
    expect(new Set(lista.map((v) => corDaEtiqueta(v, lista))).size).toBe(3);
    expect(corDaEtiqueta("roteiro")).toBe(corDaEtiqueta("Roteiro"));
    expect(corDaEtiqueta("roteiro")).toBeGreaterThanOrEqual(0);
  });

  test("projetos em ordem de título", () => {
    const ps = [pg("2", "Zeta", "primaria"), pg("1", "Alfa", "primaria"), pg("t", "T", "tarefa", "1")];
    expect(projetos(ps).map((p) => p.titulo)).toEqual(["Alfa", "Zeta"]);
  });
});
