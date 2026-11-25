// Thin wrapper over the Tauri backend. In a plain browser (`npm run dev`, e.g. the
// Claude window's browser pane) the same calls go to the Vite dev server's /api
// routes (tools/dev-api.ts), which use the same runner and the same state.json.

import { invoke } from "@tauri-apps/api/core";

export const inTauri = typeof window !== "undefined" && "__TAURI_INTERNALS__" in window;

export interface Diagnostic {
  level: string;
  message: string;
  rendered: string;
  in_user_code: boolean;
  line_start: number;
  col_start: number;
  line_end: number;
  col_end: number;
}

export interface TestResult {
  name: string;
  passed: boolean;
  output: string;
}

export interface RunResult {
  compiled: boolean;
  timed_out: boolean;
  diagnostics: Diagnostic[];
  tests: TestResult[];
  viz: VizData[];
  log: string;
  duration_ms: number;
  program?: ProgramOutput | null;
}

export interface ProgramOutput {
  stdout: string;
  stderr: string;
  exit_code: number | null;
  timed_out: boolean;
}

export type VizData =
  | {
      kind: "plot";
      title?: string;
      xLabel?: string;
      yLabel?: string;
      series: { name: string; data: (number | null)[]; step?: boolean }[];
      hlines?: { y: number; label?: string }[];
    }
  | {
      kind: "images";
      title?: string;
      images: { label: string; width: number; height: number; pixels: number[] }[];
    };

export interface AppState {
  current?: string;
  view?: "slides" | "task";
  slideIndex: Record<string, number>;
  completed: Record<string, string>; // concept id -> ISO date
  notes: Record<string, string>;
  drafts: Record<string, string>;
}

export const emptyState: AppState = { slideIndex: {}, completed: {}, notes: {}, drafts: {} };

const LS_KEY = "learn-rust-with-boti-state";

export async function loadState(): Promise<AppState> {
  try {
    let raw: AppState | null;
    if (inTauri) raw = await invoke<AppState | null>("load_state");
    else {
      try {
        raw = await api<AppState | null>("/api/state");
      } catch {
        raw = JSON.parse(localStorage.getItem(LS_KEY) ?? "null"); // static build without dev server
      }
    }
    return { ...emptyState, ...(raw ?? {}) };
  } catch (e) {
    console.error("loadState failed", e);
    return { ...emptyState };
  }
}

export async function saveState(state: AppState): Promise<void> {
  try {
    if (inTauri) await invoke("save_state", { state });
    else {
      localStorage.setItem(LS_KEY, JSON.stringify(state));
      await api("/api/state", state);
    }
  } catch (e) {
    console.error("saveState failed", e);
  }
}

export async function toolchainVersion(): Promise<string> {
  if (inTauri) return invoke<string>("toolchain_version");
  try {
    return await api<string>("/api/toolchain");
  } catch {
    return "no dev server — run `npm run dev` or the desktop app to compile code";
  }
}

export async function runTask(taskId: string, libRs: string, testsRs: string): Promise<RunResult> {
  if (inTauri) return invoke<RunResult>("run_task", { taskId, libRs, testsRs });
  return api<RunResult>("/api/run-task", { task_id: taskId, lib_rs: libRs, tests_rs: testsRs });
}

/** "▶ Run": build the code as a program (needs `fn main`) and capture what it prints. */
export async function runProgram(taskId: string, code: string): Promise<RunResult> {
  if (inTauri) return invoke<RunResult>("run_program", { taskId, code });
  return api<RunResult>("/api/run-program", { task_id: taskId, lib_rs: code });
}

async function api<T>(url: string, body?: unknown): Promise<T> {
  const res = await fetch(url, body === undefined ? undefined : { method: "POST", body: JSON.stringify(body) });
  const data = await res.json().catch(() => null);
  if (!res.ok || (data && typeof data === "object" && "error" in data && !("compiled" in data)))
    throw new Error(data?.error ?? `${url}: HTTP ${res.status}`);
  return data as T;
}
