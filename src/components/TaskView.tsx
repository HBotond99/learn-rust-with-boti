import { useEffect, useRef, useState } from "react";
import Editor, { OnMount } from "@monaco-editor/react";
import * as monaco from "monaco-editor";
import { Concept, Task } from "../course";
import { ProgramEvent, ProgramSession, RunResult, runTask, startProgram } from "../backend";
import { LspStatus, registerRustLanguageFeatures, rustLsp } from "../lsp";
import Markdown from "./Markdown";
import ResultsPanel, { ConsoleState } from "./ResultsPanel";

interface Props {
  conceptId: string;
  task: Task;
  code: string;
  onCode: (code: string) => void;
  done: boolean;
  onPassed: () => void;
  next?: Concept;
  onNext: (id: string) => void;
}

export default function TaskView({ conceptId, task, code, onCode, done, onPassed, next, onNext }: Props) {
  const [running, setRunning] = useState(false);
  const [result, setResult] = useState<RunResult | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [mode, setMode] = useState<"test" | "run">("test");
  const [needsMain, setNeedsMain] = useState(false);
  const [cons, setCons] = useState<ConsoleState | null>(null);
  const sessionRef = useRef<ProgramSession | null>(null);
  const editorRef = useRef<monaco.editor.IStandaloneCodeEditor | null>(null);
  const codeRef = useRef(code);
  codeRef.current = code;

  const hasMain = (src: string) => /\bfn\s+main\s*\(/.test(src);

  // ▶ Run: compile the code as a program and show what it prints (does not grade it).
  const runProg = async () => {
    if (running) return;
    setMode("run");
    setError(null);
    if (!hasMain(codeRef.current)) {
      setResult(null);
      setNeedsMain(true);
      return;
    }
    setNeedsMain(false);
    setRunning(true);
    sessionRef.current = null;
    setCons({ chunks: [], running: true, exitCode: null, killed: false });
    const onEvent = (e: ProgramEvent) =>
      setCons((c) => {
        if (!c) return c;
        if (e.kind === "exit") return { ...c, running: false, exitCode: e.exit_code, killed: e.killed };
        return { ...c, chunks: appendChunk(c.chunks, e.stream, e.text) };
      });
    try {
      const { result, session } = await startProgram(conceptId, codeRef.current, onEvent);
      setResult(result);
      sessionRef.current = session;
      if (!session) setCons(null);
    } catch (e) {
      setError(String(e));
      setCons(null);
    } finally {
      setRunning(false);
    }
  };

  const sendInput = (text: string) => {
    setCons((c) => (c ? { ...c, chunks: appendChunk(c.chunks, "stdin", text + "\n") } : c));
    sessionRef.current?.input(text + "\n").catch(() => {});
  };

  // leaving the task stops a program that is still waiting for input
  useEffect(() => () => void sessionRef.current?.stop().catch(() => {}), []);

  const addMain = () => {
    const ed = editorRef.current;
    if (!ed) return;
    const next = ed.getValue().replace(/\s*$/, "\n") + MAIN_TEMPLATE;
    ed.setValue(next);
    onCode(next);
    const line = next.split("\n").length - 2;
    ed.revealLineInCenter(line);
    ed.setPosition({ lineNumber: line, column: 5 });
    ed.focus();
    setNeedsMain(false);
  };

  const run = async () => {
    if (running) return;
    setMode("test");
    setNeedsMain(false);
    setRunning(true);
    setError(null);
    try {
      const r = await runTask(conceptId, codeRef.current, task.check);
      setResult(r);
      const allPassed = r.compiled && !r.timed_out && r.tests.length > 0 && r.tests.every((t) => t.passed);
      if (allPassed) onPassed();
    } catch (e) {
      setError(String(e));
    } finally {
      setRunning(false);
    }
  };
  const runRef = useRef(run);
  runRef.current = run;
  const runProgRef = useRef(runProg);
  runProgRef.current = runProg;

  // Compiler diagnostics -> squiggles in the editor
  useEffect(() => {
    const model = editorRef.current?.getModel();
    if (!model) return;
    const markers: monaco.editor.IMarkerData[] = (result?.diagnostics ?? [])
      .filter((d) => d.in_user_code)
      .map((d) => ({
        severity: d.level === "error" ? monaco.MarkerSeverity.Error : monaco.MarkerSeverity.Warning,
        message: d.message,
        startLineNumber: d.line_start,
        startColumn: d.col_start,
        endLineNumber: d.line_end,
        endColumn: d.col_end,
      }));
    monaco.editor.setModelMarkers(model, "rustc", markers);
  }, [result]);

  const onMount: OnMount = (editor, m) => {
    editorRef.current = editor;
    registerRustLanguageFeatures();
    const model = editor.getModel();
    if (model) rustLsp.attach(model);
    editor.onDidDispose(() => model && rustLsp.detach(model));
    void rustLsp.start();
    editor.addCommand(m.KeyMod.CtrlCmd | m.KeyCode.Enter, () => runRef.current());
    editor.addCommand(m.KeyCode.F5, () => runProgRef.current());
  };

  const reset = () => {
    if (confirm("Replace your code with the original starter code?")) {
      editorRef.current?.setValue(task.starter);
      onCode(task.starter);
      setResult(null);
    }
  };

  const jumpTo = (line: number, col: number) => {
    const ed = editorRef.current;
    if (!ed) return;
    ed.revealLineInCenter(line);
    ed.setPosition({ lineNumber: line, column: col });
    ed.focus();
  };

  return (
    <div className="task">
      <div className="task-desc">
        <Markdown text={task.description} />
      </div>
      <div className="task-work">
        <div className="toolbar">
          <button onClick={runProg} disabled={running} title="Compile your code as a program and show what it prints (F5)">
            {running && mode === "run" ? "⏳ Running…" : "▶ Run"}
          </button>
          <span className="muted kbd">F5</span>
          <button className="primary" onClick={run} disabled={running} title="Check your solution against the task's tests (Ctrl + Enter)">
            {running && mode === "test" ? "⏳ Compiling & testing…" : "✓ Check solution"}
          </button>
          <span className="muted kbd">Ctrl + Enter</span>
          <div className="spacer" />
          <AutocompleteChip />
          {done && <span className="pill good">✓ solved</span>}
          <button onClick={reset}>Reset code</button>
        </div>
        <div className="editor">
          <Editor
            path={`${conceptId}/src/lib.rs`}
            defaultLanguage="rust"
            defaultValue={code}
            theme="boti-dark"
            onChange={(v) => onCode(v ?? "")}
            onMount={onMount}
            options={{
              fontSize: 14,
              fontFamily: "'JetBrains Mono', 'Cascadia Code', Consolas, monospace",
              minimap: { enabled: false },
              scrollBeyondLastLine: false,
              tabSize: 4,
              automaticLayout: true,
              renderWhitespace: "selection",
              padding: { top: 10 },
              fixedOverflowWidgets: true, // suggestion/hover popups may extend past the editor
              quickSuggestions: { other: true, comments: false, strings: false },
              suggestOnTriggerCharacters: true,
              acceptSuggestionOnEnter: "smart",
              tabCompletion: "on",
              snippetSuggestions: "inline",
              parameterHints: { enabled: true },
              suggest: { showStatusBar: true, preview: true },
            }}
          />
        </div>
        <ResultsPanel
          running={running}
          mode={mode}
          cons={cons}
          onInput={sendInput}
          onEof={() => sessionRef.current?.eof().catch(() => {})}
          onStop={() => sessionRef.current?.stop().catch(() => {})}
          needsMain={needsMain}
          onAddMain={addMain}
          result={result}
          error={error}
          onJump={jumpTo}
          next={done ? next : undefined}
          onNext={onNext}
        />
      </div>
    </div>
  );
}

const MAIN_TEMPLATE = `
// ▶ Run (F5) starts here. Call your functions and print the results to try them out.
// The checker ignores main(), so you can leave it in.
fn main() {
    println!("Hello from Boti!");
}
`;

function appendChunk(chunks: ConsoleState["chunks"], stream: ConsoleState["chunks"][number]["stream"], text: string) {
  const last = chunks[chunks.length - 1];
  if (last && last.stream === stream) return [...chunks.slice(0, -1), { stream, text: last.text + text }];
  return [...chunks, { stream, text }];
}

const CHIP: Record<LspStatus, [string, string]> = {
  off: ["", ""],
  starting: ["⏳ autocomplete starting", "Starting rust-analyzer…"],
  indexing: ["⏳ autocomplete loading", "rust-analyzer is reading the standard library. Smart suggestions appear in a few seconds."],
  ready: ["🧠 smart autocomplete", "rust-analyzer is running: type-aware suggestions (Ctrl + Space), hover docs, parameter hints and live errors."],
  missing: ["⚠ basic autocomplete", ""],
  installing: ["⏳ installing rust-analyzer…", "rustup is downloading rust-analyzer and the std sources (about 1–2 minutes)."],
  error: ["⚠ basic autocomplete", ""],
};

/** Shows whether smart (rust-analyzer) autocomplete is on; offers to install it when missing. */
function AutocompleteChip() {
  const [, force] = useState(0);
  useEffect(() => rustLsp.subscribe(() => force((n) => n + 1)), []);
  const st = rustLsp.status;
  const [label, title] = CHIP[st];
  if (!label) return null;
  if (st === "missing")
    return (
      <button
        className="ac-chip warn"
        title="Smart autocomplete needs rust-analyzer. Click to install it with rustup (official Rust tool, about 1–2 minutes)."
        onClick={() => rustLsp.install()}
      >
        ⚠ basic autocomplete · install smart
      </button>
    );
  return (
    <span className={`ac-chip ${st === "ready" ? "good" : st === "error" ? "warn" : ""}`} title={title || rustLsp.detail}>
      {label}
    </span>
  );
}
