// Ajustes no Markdown que o editor grava, para respeitar o que outras ferramentas escrevem
// (AD-013). O Milkdown escapa o "[" de construções que ele não conhece, como os links e
// callouts do Obsidian; aqui o texto volta a ser como estava.

/** Desfaz escapes que estragariam `[[links]]`, `![[embeds]]` e callouts `> [!nota]`. */
export function paraArquivo(md: string): string {
  return md
    .replace(/\\\[\\\[([^\]\n]+)\]\]/g, "[[$1]]")
    .replace(/^((?:[ \t]*>[ \t]?)+)\\\[!/gm, "$1[!");
}

/** Opções de escrita do Markdown: linha divisória como `---`, o padrão do Obsidian. */
export const OPCOES_DE_ESCRITA = { rule: "-" as const };
