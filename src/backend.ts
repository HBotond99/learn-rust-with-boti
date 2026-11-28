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
  /** interactive ▶ Run: set when the program was built and started */
  run_id?: number | null;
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
      xRange?: [number, number];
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

// ------------------------------------------------------------------ interactive ▶ Run

export type ProgramEvent =
  | { kind: "out"; stream: "stdout" | "stderr" | "info"; text: string }
  | { kind: "exit"; exit_code: number | null; killed: boolean };

export interface ProgramSession {
  input(text: string): Promise<void>;
  eof(): Promise<void>;
  stop(): Promise<void>;
}

let stopListening: (() => void) | null = null;

/** Build the code and start it. Output and the exit arrive through `onEvent`; the program
 * keeps running (waiting for input) until it ends or `stop()` is called. */
export async function startProgram(
  taskId: string,
  code: string,
  onEvent: (e: ProgramEvent) => void,
  sliders: Record<string, number> = {},
): Promise<{ result: RunResult; session: ProgramSession | null }> {
  stopListening?.();
  stopListening = null;
  if (inTauri) {
    const { listen } = await import("@tauri-apps/api/event");
    // Listen *before* starting: the first output can arrive before invoke() returns.
    let runId: number | null = null;
    const early: { id: number; e: ProgramEvent }[] = [];
    const deliver = (id: number, e: ProgramEvent) => {
      if (runId === null) early.push({ id, e });
      else if (id === runId) onEvent(e);
    };
    const un1 = await listen<{ id: number; stream: "stdout" | "stderr" | "info"; text: string }>("program-output", (ev) =>
      deliver(ev.payload.id, { kind: "out", stream: ev.payload.stream, text: ev.payload.text }),
    );
    const un2 = await listen<{ id: number; exit_code: number | null; killed: boolean }>("program-exit", (ev) =>
      deliver(ev.payload.id, { kind: "exit", exit_code: ev.payload.exit_code, killed: ev.payload.killed }),
    );
    const unlisten = () => {
      un1();
      un2();
    };
    stopListening = unlisten;
    let result: RunResult;
    try {
      result = await invoke<RunResult>("start_program", { taskId, code, sliders });
    } catch (e) {
      unlisten();
      throw e;
    }
    if (result.run_id == null) {
      unlisten();
      return { result, session: null };
    }
    const id = result.run_id;
    runId = id;
    early.filter((x) => x.id === id).forEach((x) => onEvent(x.e));
    return {
      result,
      session: {
        input: (text) => invoke("program_input", { id, text }),
        eof: () => invoke("program_eof", { id }),
        stop: () => invoke("program_stop"),
      },
    };
  }

  // dev server: poll for output
  const result = await api<RunResult>("/api/program/start", { task_id: taskId, lib_rs: code, sliders });
  if (result.run_id == null) return { result, session: null };
  const id = result.run_id;
  let from = 0;
  let alive = true;
  stopListening = () => (alive = false);
  (async () => {
    while (alive) {
      const r = await api<{ events: { stream: "stdout" | "stderr" | "info"; text: string }[]; exited: boolean; exit_code: number | null; killed: boolean }>(
        `/api/program/poll?id=${id}&from=${from}`,
      ).catch(() => null);
      if (!alive || !r) break;
      from += r.events.length;
      r.events.forEach((e) => onEvent({ kind: "out", stream: e.stream, text: e.text }));
      if (r.exited) {
        onEvent({ kind: "exit", exit_code: r.exit_code, killed: r.killed });
        break;
      }
      await new Promise((res) => setTimeout(res, 120));
    }
  })();
  return {
    result,
    session: {
      input: (text) => api("/api/program/input", { id, text }),
      eof: () => api("/api/program/input", { id, eof: true }),
      stop: () => api("/api/program/stop", {}),
    },
  };
}

// ------------------------------------------------------------------ rust-analyzer transport

export interface LspTransport {
  /** directory of the scratch crate rust-analyzer works on */
  root: string;
  send(msg: string): void;
}

/** Start rust-analyzer. Rejects with a message starting with "missing:" when it isn't installed. */
export async function lspConnect(onMessage: (msg: string) => void, onExit: () => void): Promise<LspTransport> {
  if (inTauri) {
    const { listen } = await import("@tauri-apps/api/event");
    await listen<string>("lsp-message", (ev) => onMessage(ev.payload));
    await listen("lsp-exit", () => onExit());
    const root = await invoke<string>("lsp_start");
    // keep messages in order (IPC calls may overtake each other)
    let chain: Promise<unknown> = Promise.resolve();
    return {
      root,
      send: (msg) => {
        chain = chain.then(() => invoke("lsp_send", { msg })).catch((e) => console.warn("lsp_send", e));
      },
    };
  }
  const { root, from: start } = await api<{ root: string; from: number }>("/api/lsp/start", {});
  let from = start;
  (async () => {
    for (;;) {
      const r = await api<{ messages: string[]; alive: boolean }>(`/api/lsp/poll?from=${from}`).catch(() => null);
      if (!r || !r.alive) {
        onExit();
        break;
      }
      from += r.messages.length;
      r.messages.forEach(onMessage);
      await new Promise((res) => setTimeout(res, r.messages.length ? 10 : 80));
    }
  })();
  // one request at a time: parallel fetches could reorder didChange and completion
  let chain: Promise<unknown> = Promise.resolve();
  return {
    root,
    send: (msg) => {
      chain = chain.then(() => fetch("/api/lsp/send", { method: "POST", body: msg })).catch((e) => console.warn("lsp send", e));
    },
  };
}

/** `rustup component add rust-analyzer rust-src` */
export async function lspInstall(): Promise<string> {
  if (inTauri) return invoke<string>("lsp_install");
  return api<string>("/api/lsp/install", {});
}

async function api<T>(url: string, body?: unknown): Promise<T> {
  const res = await fetch(url, body === undefined ? undefined : { method: "POST", body: JSON.stringify(body) });
  const data = await res.json().catch(() => null);
  if (!res.ok || (data && typeof data === "object" && "error" in data && !("compiled" in data)))
    throw new Error(data?.error ?? `${url}: HTTP ${res.status}`);
  return data as T;
}
