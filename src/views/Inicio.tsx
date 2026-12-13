// Tela inicial (AD-027): mostra o último workspace para escolher; nada abre sozinho.

interface Props {
  ultimo: string | null;
  erro: string | null;
  onAbrirUltimo: () => void;
  onEscolherPasta: () => void;
}

export default function Inicio({ ultimo, erro, onAbrirUltimo, onEscolherPasta }: Props) {
  const nome = ultimo?.split(/[\\/]/).filter(Boolean).pop();

  return (
    <section className="inicio">
      <h1>Teia</h1>
      <p className="inicio-sub">Abra uma pasta como workspace para começar.</p>
      {ultimo && (
        <button type="button" className="inicio-ultimo" onClick={onAbrirUltimo} title={ultimo}>
          <span className="inicio-rotulo">Último workspace</span>
          <strong>{nome}</strong>
          <span className="inicio-caminho">{ultimo}</span>
        </button>
      )}
      <button type="button" className="botao" onClick={onEscolherPasta}>
        Abrir pasta…
      </button>
      {erro && <p className="topo-erro">{erro}</p>}
    </section>
  );
}
