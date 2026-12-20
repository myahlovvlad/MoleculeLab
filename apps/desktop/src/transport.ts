import { invoke } from "@tauri-apps/api/core";
import type { WorkspaceReplies, WorkspaceRequest } from "./contracts";

type ReplyType = keyof WorkspaceReplies;

// The only scientific transport is the local Tauri application service.
export async function workspace<T extends ReplyType>(request: WorkspaceRequest, type: T): Promise<WorkspaceReplies[T]> {
  const reply = await invoke<{ type: T; value: WorkspaceReplies[T] }>("workspace", { request });
  if (reply.type !== type) throw new Error("The local service returned an unexpected response.");
  return reply.value;
}

export function errorMessage(error: unknown): string {
  if (typeof error === "string") return error;
  if (error !== null && typeof error === "object" && "message" in error) return String(error.message);
  return "The local workspace request failed. Try again from the desktop app.";
}

export function requiresReopen(error: unknown): boolean {
  return error !== null && typeof error === "object" && "code" in error && error.code === "stale_revision";
}
