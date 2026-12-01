import { useState } from "react";
import type { Visao } from "./types";
import Teia from "./views/Teia";
import Pagina from "./views/Pagina";
import BaseDados from "./views/BaseDados";
import Kanban from "./views/Kanban";
import Arquivos from "./views/Arquivos";

const NAV: { id: Visao; rotulo: string }[] = [
  { id: "teia", rotulo: "Teia" },
  { id: "base", rotulo: "Base de dados" },
  { id: "kanban", rotulo: "Kanban" },
  { id: "pagina", rotulo: "Página" },
  { id: "arquivos", rotulo: "Arquivos" },
];

export default function App() {
  const [visao, setVisao] = useState<Visao>("teia");

  return (
    <div className="app">
      <header className="topo">
        <span className="marca">● Teia</span>
        <span className="topo-info">Nenhum workspace aberto</span>
      </header>
      <div className="corpo">
        <nav className="lateral" aria-label="Navegação">
          {NAV.map((item) => (
            <button
              key={item.id}
              type="button"
              className={item.id === visao ? "nav ativo" : "nav"}
              onClick={() => setVisao(item.id)}
            >
              {item.rotulo}
            </button>
          ))}
        </nav>
        <main className="conteudo">
          {visao === "teia" && <Teia />}
          {visao === "base" && <BaseDados />}
          {visao === "kanban" && <Kanban />}
          {visao === "pagina" && <Pagina />}
          {visao === "arquivos" && <Arquivos />}
        </main>
      </div>
    </div>
  );
}
