// Editor de conteúdo em blocos (editor-de-pagina RF-02), com o Crepe do Milkdown (AD-044).
// Recebe o Markdown do corpo e avisa cada mudança feita pelo usuário, já pronta para o arquivo.
import { useEffect, useRef } from "react";
import { Crepe } from "@milkdown/crepe";
import { remarkStringifyOptionsCtx } from "@milkdown/kit/core";
import "@milkdown/crepe/theme/common/style.css";
import "@milkdown/crepe/theme/frame-dark.css";
import { PT_BR } from "./locale";
import { OPCOES_DE_ESCRITA, paraArquivo } from "./markdown";
import { imagensDaPagina } from "./imagens";

interface Props {
  /** Workspace e página, para copiar e mostrar imagens (AD-034). */
  raiz: string;
  caminho: string;
  /** Markdown inicial. Para trocar o conteúdo (versão do disco), mude a `key` do componente. */
  conteudo: string;
  onMudou: (markdown: string) => void;
}

/** Eventos que mostram que a mudança veio do usuário, e não do próprio editor ao abrir. */
const INTERACAO = ["keydown", "beforeinput", "paste", "drop", "pointerdown"] as const;

export default function EditorDeConteudo({ raiz, caminho, conteudo, onMudou }: Props) {
  const caixa = useRef<HTMLDivElement>(null);
  const aoMudar = useRef(onMudou);
  aoMudar.current = onMudou;

  useEffect(() => {
    const el = caixa.current;
    if (!el) return;
    let mexeu = false;
    const marcar = () => (mexeu = true);
    INTERACAO.forEach((ev) => el.addEventListener(ev, marcar, true));

    const imagens = imagensDaPagina(raiz, caminho);
    const crepe = new Crepe({
      root: el,
      defaultValue: conteudo,
      locale: PT_BR,
      features: {
        [Crepe.Feature.Latex]: false,
        [Crepe.Feature.AI]: false,
        [Crepe.Feature.Mdx]: false,
        [Crepe.Feature.Frontmatter]: false, // o cabeçalho é editado pelo painel de propriedades
        [Crepe.Feature.TopBar]: false,
      },
      featureConfigs: {
        [Crepe.Feature.ImageBlock]: {
          onUpload: imagens.enviar,
          proxyDomURL: imagens.mostrar,
          // Sem redimensionar: o tamanho iria para o texto alternativo e sujaria o Markdown.
          resizable: false,
        },
      },
    });
    crepe.editor.config((ctx) => ctx.update(remarkStringifyOptionsCtx, (o) => ({ ...o, ...OPCOES_DE_ESCRITA })));
    crepe.on((api) =>
      api.markdownUpdated((_ctx, markdown, anterior) => {
        if (mexeu && markdown !== anterior) aoMudar.current(paraArquivo(markdown));
      }),
    );
    const criado = crepe.create();
    return () => {
      INTERACAO.forEach((ev) => el.removeEventListener(ev, marcar, true));
      void criado.then(() => crepe.destroy());
    };
  }, [conteudo, raiz, caminho]);

  return <div className="editor-conteudo" ref={caixa} />;
}
