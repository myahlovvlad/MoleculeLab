import { invoke } from "@tauri-apps/api/core";
import type { Capability, ExecutionPlan, RunResult, TaskSpec } from "./contracts";

// No implicit fallback to synthetic calculations in a browser. REST transport is a later adapter.
export const backend = {
  capabilities: () => invoke<Capability[]>("get_capabilities"),
  plan: (spec: TaskSpec) => invoke<ExecutionPlan>("plan_task", { spec }),
  run: (spec: TaskSpec, confirmedPlanHash: string) =>
    invoke<RunResult>("execute_confirmed_task", { spec, confirmedPlanHash }),
};
export function errorMessage(error: unknown): string {
  if (typeof error === "string") return error;
  if (error instanceof Error) return error.message;
  if (error !== null && typeof error === "object" && "message" in error) return String(error.message);
  return "Request failed. Start the Tauri desktop runtime and check diagnostics.";
}
