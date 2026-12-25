// Imagens no editor (editor-de-pagina RF-03, AD-034). Enviar copia o arquivo para
// `arquivos/<projeto>/` (no Rust) e devolve o caminho relativo gravado na página. Para mostrar,
// caminhos do workspace viram `data:` URLs lidos pelo Rust; links da internet ficam como estão.
import { invoke } from "@tauri-apps/api/core";

/** Endereço que o navegador já sabe mostrar sozinho. */
export function eEnderecoExterno(url: string): boolean {
  return /^(https?:|data:|blob:)/i.test(url);
}

/** Bytes em base64, em pedaços para não estourar a pilha com imagens grandes. */
export function emBase64(bytes: Uint8Array): string {
  let binario = "";
  const PEDACO = 0x8000;
  for (let i = 0; i < bytes.length; i += PEDACO) {
    binario += String.fromCharCode(...bytes.subarray(i, i + PEDACO));
  }
  return btoa(binario);
}

/** Funções de imagem do editor para uma página. */
export function imagensDaPagina(raiz: string, caminho: string) {
  const cache = new Map<string, Promise<string>>();
  return {
    async enviar(arquivo: File): Promise<string> {
      const dados = emBase64(new Uint8Array(await arquivo.arrayBuffer()));
      return invoke<string>("gravar_imagem", { raiz, caminho, nome: arquivo.name, dados });
    },
    mostrar(url: string): Promise<string> | string {
      if (!url || eEnderecoExterno(url)) return url;
      let pronto = cache.get(url);
      if (!pronto) {
        pronto = invoke<string>("ler_imagem", { raiz, caminho, url }).catch(() => url);
        cache.set(url, pronto);
      }
      return pronto;
    },
  };
}
