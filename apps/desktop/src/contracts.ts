// Wire types mirror ml-core's workspace and molecule serde contracts.
export interface ProjectSummary {
  id: number;
  title: string;
}

export interface ProjectView {
  project: ProjectSummary;
  revision: MoleculeRevision | null;
  results: ResultSummary[];
}

export interface ResultSummary {
  id: string;
  revision_id: string;
}

export interface Atom {
  id: string;
  atomic_number: number;
  symbol: string;
  isotope: number | null;
  formal_charge: number;
  attached_hydrogens: number;
  bracket_hydrogens: number | null;
  aromatic: boolean;
  tetrahedral: { ligands: (string | null)[]; parity: number } | null;
}

export interface Bond {
  id: string;
  a: string;
  b: string;
  order: "single" | "double" | "triple" | "aromatic";
  double_bond: { left: string; right: string; opposite: boolean } | null;
}

export interface MoleculeRevision {
  schema_version: number;
  revision_id: string;
  source_smiles: string;
  content_sha256: string;
  source_sha256: string;
  parser_revision: string;
  atoms: Atom[];
  bonds: Bond[];
  geometry: {
    topology_sha256: string;
    units: string;
    origin: "imported" | "generated" | "optimized" | "user_edited";
    atom_order: string[];
    xyz_angstrom: [number, number, number][];
  } | null;
}

export interface DescriptorOffer {
  id: string;
  unit: string;
  available: boolean;
  reason: string | null;
}

export interface DescriptorPlan {
  schema_version: number;
  project_id: number;
  revision_id: string;
  content_sha256: string;
  template: string;
  provider: string;
  provider_revision: string;
  provider_build: string;
  method: string;
  limitations: string;
  offers: DescriptorOffer[];
  atom_count: number;
  cpu_threads: number;
  cache_key: string;
  plan_hash: string;
}

export interface DescriptorValue {
  id: string;
  value: number | string | null;
  unit: string;
  reason: string | null;
}

export interface DescriptorRun {
  result_id: string;
  result: { schema_version: number; plan: DescriptorPlan; values: DescriptorValue[] };
  cache_hit: boolean;
}

export type ExportFormat = "csv" | "json" | "html";
export interface ExportReceipt {
  path: string;
  sha256: string;
}

type ProjectRequest = { project_id: number };
type ImportRequest = ProjectRequest & { expected_revision: string | null; smiles: string };
type RevisionRequest = ProjectRequest & { revision_id: string };
type ResultRequest = ProjectRequest & { result_id: string };

export type WorkspaceRequest =
  | { action: "list_projects" }
  | { action: "create_project"; title: string }
  | ({ action: "open_project" } & ProjectRequest)
  | ({ action: "preview_import" | "import_smiles" } & ImportRequest)
  | ({ action: "read_revision" | "preview" } & RevisionRequest)
  | ({ action: "execute"; plan_hash: string } & RevisionRequest)
  | ({ action: "read_result" | "reproduce" } & ResultRequest)
  | ({ action: "export"; format: ExportFormat } & ResultRequest);

export interface WorkspaceReplies {
  projects: ProjectSummary[];
  project: ProjectView;
  molecule: MoleculeRevision;
  plan: DescriptorPlan;
  run: DescriptorRun;
  export: ExportReceipt;
}

export interface Atom3D {
  index: number;
  symbol: string;
  x: number;
  y: number;
  z: number;
  formal_charge: number;
  x2d?: number;
  y2d?: number;
}

export interface BondInfo {
  begin: number;
  end: number;
  order: number;
}

export interface MolBuildResult {
  ok: boolean;
  error?: string;
  smiles?: string;
  formula?: string;
  num_atoms?: number;
  num_bonds?: number;
  atoms?: Atom3D[];
  bonds?: BondInfo[];
  molecular_weight?: number;
  tpsa?: number;
  logp?: number;
}

export async function parseEditorMolecule(
  smiles: string,
  add3d: boolean
): Promise<MolBuildResult> {
  const { invoke } = await import("@tauri-apps/api/core");
  return invoke<MolBuildResult>("parse_editor_molecule", { smiles, add3d });
}

export async function graphToSmiles(
  atoms: Atom3D[],
  bonds: BondInfo[]
): Promise<MolBuildResult> {
  const { invoke } = await import("@tauri-apps/api/core");
  return invoke<MolBuildResult>("graph_to_smiles", { atoms, bonds });
}