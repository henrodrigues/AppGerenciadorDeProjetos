// Lista dos arquivos que exigiram atenção na leitura, com o motivo (RF-05).
// Arquivos sem cabeçalho cuja pasta permite deduzir a página têm o botão de conversão (AD-022, AD-038).
import type { Aviso, TipoPagina } from "../types";

interface Props {
  avisos: Aviso[];
  onConverter: (aviso: Aviso, tipo: TipoPagina) => void;
  onFechar: () => void;
}

export default function Avisos({ avisos, onConverter, onFechar }: Props) {
  const ordenados = [...avisos].sort((a, b) => (a.tipo === b.tipo ? 0 : a.tipo === "problema" ? -1 : 1));
  return (
    <section className="avisos" aria-label="Problemas e correções">
      <header className="avisos-topo">
        <strong>Problemas e correções</strong>
        <button type="button" className="botao" onClick={onFechar}>
          Fechar
        </button>
      </header>
      {ordenados.length === 0 ? (
        <p className="avisos-vazio">Nenhum aviso.</p>
      ) : (
        <ul className="avisos-lista">
          {ordenados.map((a) => (
            <li key={`${a.tipo}:${a.caminho}:${a.mensagem}`} className="aviso">
              <span className={a.tipo === "problema" ? "aviso-tipo topo-erro" : "aviso-tipo topo-corrigido"}>
                {a.tipo === "problema" ? "Problema" : "Corrigido"}
              </span>
              <span className="aviso-texto">
                <span className="aviso-caminho">{a.caminho}</span>
                <span className="aviso-motivo">{a.mensagem}</span>
              </span>
              {a.conversao?.escolher_tipo ? (
                <span className="aviso-acoes">
                  <span className="aviso-motivo">A pasta não indica o tipo. Converter em:</span>
                  <button type="button" className="botao" onClick={() => onConverter(a, "tarefa")}>
                    Tarefa…
                  </button>
                  <button type="button" className="botao" onClick={() => onConverter(a, "parte")}>
                    Parte…
                  </button>
                </span>
              ) : (
                a.conversao && (
                  <button type="button" className="botao" onClick={() => onConverter(a, a.conversao!.tipo)}>
                    Converter em página…
                  </button>
                )
              )}
            </li>
          ))}
        </ul>
      )}
    </section>
  );
}
