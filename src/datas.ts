/** Data de hoje no fuso do computador, no formato do cabeçalho (AAAA-MM-DD). */
export function hoje(): string {
  const d = new Date();
  const dois = (n: number) => String(n).padStart(2, "0");
  return `${d.getFullYear()}-${dois(d.getMonth() + 1)}-${dois(d.getDate())}`;
}
