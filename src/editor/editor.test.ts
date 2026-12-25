// @vitest-environment jsdom
// Testes do editor sem a tela do app: Markdown de ida e volta (editor-de-pagina CA-02, CA-04,
// CA-10), gravação automática (CA-07, CA-13) e página alterada fora do app (mudancas-externas
// CA-05, CA-06).
import { describe, expect, test, vi } from "vitest";
import { Editor, defaultValueCtx, remarkStringifyOptionsCtx, rootCtx } from "@milkdown/kit/core";
import { commonmark } from "@milkdown/kit/preset/commonmark";
import { gfm } from "@milkdown/kit/preset/gfm";
import { imageBlockComponent, imageBlockConfig } from "@milkdown/kit/component/image-block";
import { getMarkdown } from "@milkdown/kit/utils";
import { OPCOES_DE_ESCRITA, paraArquivo } from "./markdown";
import { GravacaoAutomatica, mudancaExterna } from "./gravacao";
import { eEnderecoExterno, emBase64 } from "./imagens";

/** Abre o texto no Milkdown (mesmos presets do Crepe) e devolve o que seria gravado. */
async function idaEVolta(md: string) {
  const editor = await Editor.make()
    .config((ctx) => {
      ctx.set(rootCtx, document.createElement("div"));
      ctx.set(defaultValueCtx, md);
      ctx.update(remarkStringifyOptionsCtx, (o) => ({ ...o, ...OPCOES_DE_ESCRITA }));
      ctx.update(imageBlockConfig.key, (c) => ({ ...c, resizable: false }));
    })
    .use(commonmark)
    .use(gfm)
    .use(imageBlockComponent)
    .create();
  const saida = paraArquivo(editor.action(getMarkdown()));
  await editor.destroy();
  return saida;
}

describe("Markdown de ida e volta", () => {
  // CA-02: cada bloco de AD-016 continua igual no arquivo.
  test.each([
    ["títulos e parágrafo", "# Título\n\n## Subtítulo\n\nParágrafo com **negrito**, _itálico_ e `código`.\n"],
    ["lista", "* item a\n* item b\n"],
    ["lista numerada", "1. um\n2. dois\n"],
    ["lista de tarefas", "- [ ] tarefa\n- [x] feita\n"],
    ["citação", "> citação\n"],
    ["código", "```js\nconst a = 1;\n```\n"],
    ["link", "Veja [o site](https://exemplo.com).\n"],
    ["tabela", "| a | b |\n| - | - |\n| 1 | 2 |\n"],
    ["divisória", "Antes\n\n---\n\nDepois\n"],
    ["imagem copiada (AD-034)", "![foto](../../arquivos/Projeto/foto.png)\n"],
    ["imagem com espaço no caminho", "![](<../../arquivos/Meu projeto/foto.png>)\n"],
    ["imagem no meio do texto", "Veja ![ícone](../../arquivos/P/i.png) aqui.\n"],
    ["imagem da internet", "![logo](https://exemplo.com/logo.png)\n"],
  ])("%s", async (_, md) => {
    expect(await idaEVolta(md)).toBe(md);
  });

  // CA-10 e AD-013: trechos que o editor não conhece continuam idênticos.
  test.each([
    ["links do Obsidian", "Veja [[Outra página]], [[Nota|apelido]] e ![[foto.png]].\n"],
    ["callout", "> [!note] Atenção\n> texto\n"],
    ["HTML", "<div align=\"center\">centro</div>\n"],
    ["comentário do Obsidian", "%% nota escondida %%\n"],
    ["escape do usuário", "Texto com \\* asterisco e #tag\n"],
  ])("%s", async (_, md) => {
    expect(await idaEVolta(md)).toBe(md);
  });
});

describe("gravação automática", () => {
  // CA-07: grava sozinho depois da pausa, uma vez só, com o último texto.
  test("grava depois da pausa", () => {
    vi.useFakeTimers();
    const gravar = vi.fn();
    const g = new GravacaoAutomatica(gravar, 800);
    g.mudou("a");
    vi.advanceTimersByTime(500);
    g.mudou("ab");
    vi.advanceTimersByTime(799);
    expect(gravar).not.toHaveBeenCalled();
    vi.advanceTimersByTime(1);
    expect(gravar).toHaveBeenCalledExactlyOnceWith("ab");
    vi.useRealTimers();
  });

  // CA-13: com outra pausa, grava depois do novo valor.
  test("pausa ajustável", () => {
    vi.useFakeTimers();
    const gravar = vi.fn();
    const g = new GravacaoAutomatica(gravar, 2000);
    g.mudou("x");
    vi.advanceTimersByTime(1999);
    expect(gravar).not.toHaveBeenCalled();
    vi.advanceTimersByTime(1);
    expect(gravar).toHaveBeenCalledWith("x");
    vi.useRealTimers();
  });

  test("gravar agora e descartar", () => {
    vi.useFakeTimers();
    const gravar = vi.fn();
    const g = new GravacaoAutomatica(gravar, 800);
    g.mudou("pendente");
    g.agora();
    expect(gravar).toHaveBeenCalledWith("pendente");
    g.mudou("outro");
    g.descartar();
    vi.advanceTimersByTime(5000);
    expect(gravar).toHaveBeenCalledTimes(1);
    expect(g.temPendente).toBe(false);
    vi.useRealTimers();
  });
});

describe("página alterada fora do app (AD-015)", () => {
  test("sem edição pendente, recarrega (CA-05)", () => {
    expect(mudancaExterna("v1", "v1", "v2")).toBe("recarregar");
  });
  test("com edição pendente, pergunta (CA-06)", () => {
    expect(mudancaExterna("v1", "v1 editada", "v2")).toBe("perguntar");
  });
  test("a própria gravação do app não conta como mudança", () => {
    expect(mudancaExterna("v1", "v1", "v1")).toBe("nada");
    expect(mudancaExterna("v1", "v2", "v2")).toBe("nada");
  });
});

describe("Imagens", () => {
  test("base64 confere com o btoa", () => {
    const bytes = new Uint8Array(70000).map((_, i) => i % 251);
    expect(atob(emBase64(bytes)).length).toBe(70000);
    expect(emBase64(new TextEncoder().encode("Teia"))).toBe("VGVpYQ==");
  });

  test("links da internet são mostrados direto; caminhos do workspace passam pelo Rust", () => {
    expect(eEnderecoExterno("https://exemplo.com/a.png")).toBe(true);
    expect(eEnderecoExterno("data:image/png;base64,AAAA")).toBe(true);
    expect(eEnderecoExterno("../../arquivos/P/a.png")).toBe(false);
  });
});
