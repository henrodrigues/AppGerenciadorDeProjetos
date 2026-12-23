// Modelo de dados: espelha o cabeçalho (frontmatter) de cada página .md.
// Ver docs/ESPECIFICACAO.md, seção "Formato das páginas".

export type TipoPagina = "primaria" | "parte" | "tarefa";

export interface Pagina {
  /** Identificador fixo (ULID). Não muda quando o arquivo é renomeado. */
  id: string;
  titulo: string;
  tipo: TipoPagina;
  /** id da página de onde esta nasceu. A página primária não tem pai. */
  pai?: string;
  projeto: string;
  /** Coluna do Kanban da parte pai (só para páginas dentro de um Kanban). */
  coluna?: string;
  status?: string;
  prazo?: string;
  prioridade?: string;
  criado?: string;
  tags: string[];
  /** Só em partes: colunas personalizadas do Kanban desta parte. */
  colunas?: string[];
  /** Só na primária: propriedades que viram colunas da base de dados (AD-043). */
  propriedades?: string[];
  /** Caminho do arquivo .md, relativo à raiz do workspace. */
  caminho: string;
}

/** Situação da pasta escolhida: já é workspace ou precisa ser preparada. */
export type EstadoPasta = "workspace" | "sem_estrutura";

/** "problema": ficou de fora ou precisa de atenção; "corrigido": o app consertou sozinho. */
export type TipoAviso = "problema" | "corrigido";

/** Arquivo ou pasta que exigiu atenção durante a leitura, e o motivo. */
export interface Aviso {
  caminho: string;
  mensagem: string;
  tipo: TipoAviso;
  /** Só em arquivos sem cabeçalho cuja pasta permite deduzir a página (AD-038). */
  conversao?: Conversao;
}

/** Proposta de conversão de um arquivo sem cabeçalho: o que vai para o cabeçalho. */
export interface Conversao {
  tipo: TipoPagina;
  pai?: string;
  projeto?: string;
  /** A pasta não indica o tipo: o usuário escolhe entre tarefa e parte (AD-041). */
  escolher_tipo?: boolean;
}

/** Listas de valores de status e prioridade, em .app/listas.yaml (AD-010, AD-045). */
export interface Listas {
  status: string[];
  prioridade: string[];
}

/** Resultado do comando `ler_workspace` (ver src-tauri/src/workspace.rs e lib.rs). */
export interface Workspace {
  paginas: Pagina[];
  avisos: Aviso[];
  listas: Listas;
}

export type Visao = "teia" | "pagina" | "base" | "kanban" | "arquivos";
