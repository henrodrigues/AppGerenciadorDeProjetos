// Gravação automática (editor-de-pagina RF-06, RN-06) e página alterada fora do app
// (mudancas-externas RF-03, AD-015). Lógica sem tela, para poder testar.

/** Pausa na digitação antes de gravar. Ajustável aqui sem mexer no resto do editor (RN-06). */
export const PAUSA_PARA_GRAVAR_MS = 800;

/** Agenda a gravação para depois de uma pausa; cada mudança nova reinicia a contagem. */
export class GravacaoAutomatica {
  private pendente: string | null = null;
  private relogio: ReturnType<typeof setTimeout> | null = null;

  constructor(
    private readonly gravar: (texto: string) => void,
    private readonly pausa = PAUSA_PARA_GRAVAR_MS,
  ) {}

  mudou(texto: string) {
    this.pendente = texto;
    if (this.relogio) clearTimeout(this.relogio);
    this.relogio = setTimeout(() => this.agora(), this.pausa);
  }

  /** Grava já o que estiver pendente (ao trocar de página ou fechar o editor). */
  agora() {
    if (this.relogio) clearTimeout(this.relogio);
    this.relogio = null;
    const texto = this.pendente;
    this.pendente = null;
    if (texto !== null) this.gravar(texto);
  }

  /** Esquece o que estava pendente (o usuário escolheu a versão do arquivo). */
  descartar() {
    if (this.relogio) clearTimeout(this.relogio);
    this.relogio = null;
    this.pendente = null;
  }

  get temPendente() {
    return this.pendente !== null;
  }
}

/**
 * O que fazer quando o arquivo muda no disco com a página aberta (AD-015).
 * `base`: última versão lida ou gravada pelo app; `atual`: o que está no editor;
 * `disco`: o que o arquivo tem agora.
 */
export function mudancaExterna(base: string, atual: string, disco: string): "nada" | "recarregar" | "perguntar" {
  if (disco === base || disco === atual) return "nada";
  return atual === base ? "recarregar" : "perguntar";
}
