// Painel "Criar novo" (criar-projeto RF-01, RF-02): pede o nome do projeto e as
// propriedades que viram colunas da base (AD-036, AD-043). Cancelar não cria nada (RN-03).
import { useState } from "react";

/** Propriedades oferecidas, na ordem gravada no arquivo; as marcadas vêm assim de início (AD-043). */
const PROPRIEDADES = [
  { id: "status", rotulo: "Status", marcada: true },
  { id: "prioridade", rotulo: "Prioridade", marcada: true },
  { id: "prazo", rotulo: "Prazo", marcada: true },
  { id: "tags", rotulo: "Tags", marcada: true },
  { id: "criado", rotulo: "Criado em", marcada: false },
];

interface Props {
  /** Cria o projeto; devolve a mensagem de erro, ou `null` se deu certo. */
  onCriar: (nome: string, propriedades: string[]) => Promise<string | null>;
  onCancelar: () => void;
}

export default function CriarProjeto({ onCriar, onCancelar }: Props) {
  const [nome, setNome] = useState("");
  const [marcadas, setMarcadas] = useState(() => PROPRIEDADES.filter((p) => p.marcada).map((p) => p.id));
  const [erro, setErro] = useState<string | null>(null);
  const [criando, setCriando] = useState(false);

  function alternar(id: string) {
    setMarcadas((atual) => (atual.includes(id) ? atual.filter((p) => p !== id) : [...atual, id]));
  }

  async function concluir(evento: React.FormEvent) {
    evento.preventDefault();
    if (!nome.trim()) {
      setErro("Dê um nome ao projeto.");
      return;
    }
    setCriando(true);
    const ordem = PROPRIEDADES.map((p) => p.id).filter((id) => marcadas.includes(id));
    const falha = await onCriar(nome, ordem);
    setCriando(false);
    setErro(falha);
  }

  return (
    <section className="painel-criar" aria-label="Criar novo projeto">
      <form onSubmit={(e) => void concluir(e)}>
        <header className="avisos-topo">
          <strong>Criar novo projeto</strong>
        </header>
        <div className="criar-corpo">
          <label className="criar-campo">
            <span>Nome do projeto</span>
            <input
              autoFocus
              className="criar-nome"
              value={nome}
              placeholder="Ex.: Vídeo institucional"
              onChange={(e) => {
                setNome(e.target.value);
                setErro(null);
              }}
            />
          </label>
          <fieldset className="criar-campo criar-propriedades">
            <legend>Colunas da base de dados</legend>
            {PROPRIEDADES.map((p) => (
              <label key={p.id} className="criar-opcao">
                <input type="checkbox" checked={marcadas.includes(p.id)} onChange={() => alternar(p.id)} />
                {p.rotulo}
              </label>
            ))}
          </fieldset>
          {erro && <p className="criar-erro topo-erro">{erro}</p>}
          <div className="criar-acoes">
            <button type="button" className="botao" onClick={onCancelar} disabled={criando}>
              Cancelar
            </button>
            <button type="submit" className="botao botao-principal" disabled={criando}>
              {criando ? "Criando…" : "Criar projeto"}
            </button>
          </div>
        </div>
      </form>
    </section>
  );
}
