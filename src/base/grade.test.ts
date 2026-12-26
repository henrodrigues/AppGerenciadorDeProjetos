// Testes das regras da grade (base-de-dados CA-01 a CA-03).
import { describe, expect, test } from "vitest";
import type { Pagina } from "../types";
import { buscar, colunasDaBase, eTarefaIsolada, podeVirarParte, corDaEtiqueta, filtrar, linhasDaBase, opcoesDoFiltro, ordenar, projetos } from "./grade";
import type { Listas } from "../types";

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

describe("Filtrar, ordenar e buscar", () => {
  const listas: Listas = { status: ["A fazer", "Em andamento", "Concluído"], prioridade: ["Alta", "Média", "Baixa"] };
  const linhas = [
    pg("1", "Roteiro", "tarefa", "P", { status: "Em andamento", prazo: "2027-02-10" }),
    pg("2", "Gravação", "tarefa", "P", { status: "A fazer", tags: ["roteiro"], prazo: "2027-01-05", prioridade: "Baixa" }),
    pg("3", "Edição", "tarefa", "P", { status: "Em andamento", prioridade: "Alta" }),
    pg("4", "Trilha", "parte", "P", { tags: ["música"], prazo: "2027-03-01", prioridade: "Média" }),
  ];
  const titulos = (ps: { titulo: string }[]) => ps.map((p) => p.titulo);

  test("CA-04: filtrar status = Em andamento", () => {
    expect(titulos(filtrar(linhas, { status: "Em andamento" }))).toEqual(["Roteiro", "Edição"]);
  });

  test("filtros se somam; tag e sem valor", () => {
    expect(titulos(filtrar(linhas, { status: "Em andamento", prioridade: "Alta" }))).toEqual(["Edição"]);
    expect(titulos(filtrar(linhas, { tags: "roteiro" }))).toEqual(["Gravação"]);
    expect(titulos(filtrar(linhas, { status: "" }))).toEqual(["Trilha"]);
    expect(titulos(filtrar(linhas, { tags: "" }))).toEqual(["Roteiro", "Edição"]);
  });

  test("opções do filtro: a lista e os valores usados", () => {
    expect(opcoesDoFiltro("status", [...linhas, pg("5", "X", "tarefa", "P", { status: "Pausado" })], listas)).toEqual([
      "A fazer",
      "Em andamento",
      "Concluído",
      "Pausado",
    ]);
    expect(opcoesDoFiltro("tags", linhas, listas)).toEqual(["música", "roteiro"]);
  });

  test("CA-05: ordenar por prazo, crescente e depois decrescente; sem prazo no fim", () => {
    expect(titulos(ordenar(linhas, { coluna: "prazo", crescente: true }, listas))).toEqual([
      "Gravação",
      "Roteiro",
      "Trilha",
      "Edição",
    ]);
    expect(titulos(ordenar(linhas, { coluna: "prazo", crescente: false }, listas))).toEqual([
      "Trilha",
      "Roteiro",
      "Gravação",
      "Edição",
    ]);
  });

  test("prioridade segue a ordem da lista; título em ordem alfabética", () => {
    expect(titulos(ordenar(linhas, { coluna: "prioridade", crescente: true }, listas))).toEqual([
      "Edição",
      "Trilha",
      "Gravação",
      "Roteiro",
    ]);
    expect(titulos(ordenar(linhas, { coluna: "titulo", crescente: true }, listas))).toEqual([
      "Edição",
      "Gravação",
      "Roteiro",
      "Trilha",
    ]);
  });

  test("CA-06: busca no título e nas propriedades, não no texto", () => {
    // a terceira página tem "roteiro" só no corpo, que a grade nem recebe
    const comCorpo = [...linhas, pg("6", "Reunião", "tarefa", "P")];
    expect(titulos(buscar(comCorpo, "roteiro"))).toEqual(["Roteiro", "Gravação"]);
  });

  test("busca ignora acentos e maiúsculas; vazia mostra tudo", () => {
    expect(titulos(buscar(linhas, "EDICAO"))).toEqual(["Edição"]);
    expect(titulos(buscar(linhas, "musica"))).toEqual(["Trilha"]);
    expect(titulos(buscar(linhas, "2027-01"))).toEqual(["Gravação"]);
    expect(buscar(linhas, "  ")).toHaveLength(4);
  });

  test("CA-11: nada disso muda as linhas", () => {
    const copia = JSON.stringify(linhas);
    filtrar(linhas, { status: "A fazer" });
    ordenar(linhas, { coluna: "prazo", crescente: false }, listas);
    buscar(linhas, "x");
    expect(JSON.stringify(linhas)).toBe(copia);
  });
});

test("marcar-parte-tarefa RN-04: só tarefa isolada pode virar parte", () => {
  expect(eTarefaIsolada(pg("t", "T", "tarefa", "P"))).toBe(true);
  expect(eTarefaIsolada(pg("d", "Dentro", "tarefa", "parte1"))).toBe(false);
  expect(eTarefaIsolada(pg("s", "Sem pai", "tarefa"))).toBe(false);
  expect(eTarefaIsolada(pg("p", "Parte", "parte", "P"))).toBe(false);
});

test("parte-aninhada: tarefa de parte também pode virar parte (AD-054)", () => {
  const paginas = [pg("P", "Projeto", "primaria"), pg("m", "Montagem", "parte", "P"), pg("x", "Outra tarefa", "tarefa", "P")];
  expect(podeVirarParte(pg("t", "Isolada", "tarefa", "P"), paginas)).toBe(true);
  expect(podeVirarParte(pg("c", "Cortar", "tarefa", "m"), paginas)).toBe(true);
  expect(podeVirarParte(pg("d", "Detalhe", "tarefa", "x"), paginas)).toBe(false);
  expect(podeVirarParte(pg("s", "Sem pai", "tarefa"), paginas)).toBe(false);
  expect(podeVirarParte(pg("m2", "Parte", "parte", "m"), paginas)).toBe(false);
});
