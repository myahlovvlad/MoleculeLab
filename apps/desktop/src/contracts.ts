// Wire contract mirrors Rust serde; do not add calculations to this layer.
export type Operation = "atom_formula" | "descriptors" | "quantum_single_point" | "molecular_dynamics" | "docking";
export interface TaskSpec {
  schema_version: 1;
  operation: Operation;
  inventory: { elements: string[] };
  budget: { cpu_threads: number; memory_mib: number; timeout_ms: number };
  allow_remote: false;
}
export interface Capability {
  provider: string;
  version: string;
  operations: Operation[];
  available: boolean;
  reason: string;
}
export interface ExecutionPlan {
  provider: string;
  provider_version: string;
  request_hash: string;
  plan_hash: string;
  estimate: { cpu_threads: number; memory_mib: number; time_ms: number; basis: string };
  requires_user_confirmation: boolean;
}
export interface RunResult {
  operation: Operation;
  provider: string;
  provider_version: string;
  request_hash: string;
  plan_hash: string;
  formula: string;
  atom_count: number;
  result_sha256: string;
  elapsed_micros: number;
  scientific_scope: string;
}
export const example: TaskSpec = {
  schema_version: 1, operation: "atom_formula",
  inventory: { elements: ["O", "H", "H"] },
  budget: { cpu_threads: 1, memory_mib: 64, timeout_ms: 1000 },
  allow_remote: false,
};
