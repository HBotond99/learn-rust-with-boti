import { useEffect, useRef, useState } from "react";
import { Concept } from "../course";
import { Diagnostic, RunResult } from "../backend";
import Plot from "../visuals/Plot";
import ImageGrid from "../visuals/ImageGrid";

/** What the interactive ▶ Run console shows. */
export interface ConsoleState {
  chunks: { stream: "stdout" | "stderr" | "stdin" | "info"; text: string }[];
  running: boolean;
  exitCode: number | null;
  killed: boolean;
}

interface Props {
  running: boolean;
  mode: "test" | "run";
  cons: ConsoleState | null;
  onInput: (line: string) => void;
  onEof: () => void;
  onStop: () => void;
  needsMain: boolean;
  onAddMain: () => void;
  result: RunResult | null;
  error: string | null;
  onJump: (line: number, col: number) => void;
  next?: Concept;
  onNext: (id: string) => void;
}

const pretty = (name: string) => name.replace(/^.*::/, "").replace(/_/g, " ");

function Diag({ d, onJump }: { d: Diagnostic; onJump: (line: number, col: number) => void }) {
  return (
    <pre
      className={`diag ${d.level} ${d.in_user_code ? "clickable" : ""}`}
      onClick={() => d.in_user_code && onJump(d.line_start, d.col_start)}
      title={d.in_user_code ? "Click to jump to this line" : undefined}
    >
      {d.rendered || d.message}
    </pre>
  );
}

/** A terminal for the running program: its output, plus a line to type its input. */
function Console({ cons, onInput, onEof }: { cons: ConsoleState; onInput: (line: string) => void; onEof: () => void }) {
  const [line, setLine] = useState("");
  const [history, setHistory] = useState<string[]>([]);
  const [hIdx, setHIdx] = useState(-1);
  const outRef = useRef<HTMLDivElement>(null);
  const inRef = useRef<HTMLInputElement>(null);

  // keep the newest output in view; focus the input as soon as the program starts
  useEffect(() => {
    const el = outRef.current;
    if (el) el.scrollTop = el.scrollHeight;
  }, [cons.chunks]);
  useEffect(() => {
    if (cons.running) inRef.current?.focus({ preventScroll: true });
  }, [cons.running]);

  const submit = () => {
    onInput(line);
    if (line.trim()) setHistory((h) => [line, ...h.filter((x) => x !== line)].slice(0, 50));
    setHIdx(-1);
    setLine("");
  };
  const empty = cons.chunks.length === 0;

  return (
    <div className="console" onClick={() => cons.running && window.getSelection()?.isCollapsed && inRef.current?.focus()}>
      <div className="console-title">Output</div>
      <div className="console-body" ref={outRef}>
        {empty ? (
          <pre className="console-out muted">
            {cons.running ? "(waiting for output…)" : '(nothing printed — use println!("{}", value) to see values)'}
          </pre>
        ) : (
          <pre className="console-out">
            {cons.chunks.map((c, i) => (
              <span key={i} className={`cs-${c.stream}`}>
                {c.text}
              </span>
            ))}
          </pre>
        )}
      </div>
      {cons.running && (
        <div className="console-input">
          <span className="prompt">›</span>
          <input
            ref={inRef}
            value={line}
            placeholder="Type input for your program and press Enter"
            spellCheck={false}
            onChange={(e) => setLine(e.target.value)}
            onKeyDown={(e) => {
              if (e.key === "Enter") {
                e.preventDefault();
                submit();
              } else if (e.key === "ArrowUp" && history.length) {
                e.preventDefault();
                const i = Math.min(hIdx + 1, history.length - 1);
                setHIdx(i);
                setLine(history[i]);
              } else if (e.key === "ArrowDown") {
                e.preventDefault();
                const i = hIdx - 1;
                setHIdx(Math.max(i, -1));
                setLine(i >= 0 ? history[i] : "");
              } else if ((e.key === "d" || e.key === "z") && e.ctrlKey) {
                e.preventDefault();
                onEof();
              }
            }}
          />
          <button className="small" onClick={onEof} title="Close the input (Ctrl + D): the program's next read gets end-of-input">
            End input
          </button>
        </div>
      )}
    </div>
  );
}

export default function ResultsPanel({
  running,
  mode,
  cons,
  onInput,
  onEof,
  onStop,
  needsMain,
  onAddMain,
  result,
  error,
  onJump,
  next,
  onNext,
}: Props) {
  if (needsMain)
    return (
      <div className="results">
        <div className="results-head">
          <span className="pill warn">No fn main() yet</span>
        </div>
        <p className="run-help">
          A program starts in <code>fn main()</code>. Task code is a set of functions, so to try them out add a{" "}
          <code>main</code> that calls them and prints the results with <code>println!</code>. The checker ignores{" "}
          <code>main</code>, so you can leave it in.
        </p>
        <button className="primary" onClick={onAddMain}>
          + Add a main() to my code
        </button>
      </div>
    );
  if (running && !result)
    return (
      <div className="results">
        <div className="muted">Compiling… the very first run builds the test harness and takes longer.</div>
      </div>
    );
  if (error)
    return (
      <div className="results">
        <pre className="diag error">{error}</pre>
      </div>
    );
  if (!result)
    return (
      <div className="results">
        <div className="muted">
          <b>▶ Run</b> (F5) runs your code and shows what it prints. <b>✓ Check solution</b> (Ctrl + Enter) tests it
          against the task. Compiler errors appear here and as red squiggles.
        </div>
      </div>
    );

  const errors = result.diagnostics.filter((d) => d.level === "error");
  const warnings = result.diagnostics.filter((d) => d.level === "warning");
  const diagList = (
    <>
      {errors.map((d, k) => (
        <Diag key={k} d={d} onJump={onJump} />
      ))}
      {warnings.length > 0 && (
        <details className="warnings">
          <summary>
            {warnings.length} warning{warnings.length === 1 ? "" : "s"}
          </summary>
          {warnings.map((d, k) => (
            <Diag key={k} d={d} onJump={onJump} />
          ))}
        </details>
      )}
    </>
  );

  if (mode === "run") {
    const panicked = !!cons?.chunks.some((c) => c.stream === "stderr" && c.text.includes("panicked"));
    return (
      <div className={`results ${running ? "stale" : ""}`}>
        <div className="results-head">
          {result.timed_out ? (
            <span className="pill bad">⏱ compiling timed out</span>
          ) : !result.compiled ? (
            <span className="pill bad">✗ does not compile — {errors.length} error{errors.length === 1 ? "" : "s"}</span>
          ) : !cons ? (
            <span className="pill bad">✗ no program was built</span>
          ) : cons.running ? (
            <span className="pill run">● running — type input below the output</span>
          ) : cons.killed ? (
            <span className="pill warn">■ stopped</span>
          ) : cons.exitCode === 0 ? (
            <span className="pill good">▶ finished (exit code 0)</span>
          ) : (
            <span className="pill bad">
              ✗ {panicked ? "panicked" : "failed"} (exit code {cons.exitCode ?? "?"})
            </span>
          )}
          <span className="muted">compiled in {(result.duration_ms / 1000).toFixed(1)} s</span>
          <div className="spacer" />
          {cons?.running && (
            <button className="small" onClick={onStop} title="Stop the program">
              ■ Stop
            </button>
          )}
        </div>
        {diagList}
        {cons && <Console cons={cons} onInput={onInput} onEof={onEof} />}
        {!result.compiled && result.diagnostics.length === 0 && result.log && <pre className="diag error">{result.log.slice(-4000)}</pre>}
      </div>
    );
  }

  const passed = result.tests.filter((t) => t.passed).length;
  const allPassed = result.compiled && result.tests.length > 0 && passed === result.tests.length;

  return (
    <div className={`results ${running ? "stale" : ""}`}>
      <div className="results-head">
        {result.timed_out ? (
          <span className="pill bad">⏱ timed out — is there an endless loop?</span>
        ) : !result.compiled ? (
          <span className="pill bad">✗ does not compile — {errors.length} error{errors.length === 1 ? "" : "s"}</span>
        ) : allPassed ? (
          <span className="pill good">✓ all {passed} tests passed</span>
        ) : (
          <span className="pill warn">
            {passed} / {result.tests.length} tests passed
          </span>
        )}
        <span className="muted">{(result.duration_ms / 1000).toFixed(1)} s</span>
        {allPassed && next && (
          <button className="primary" onClick={() => onNext(next.id)}>
            Next: {next.title} →
          </button>
        )}
      </div>

      {allPassed && <div className="celebrate">🦀 Concept complete — new entries were added to your cheat sheet.</div>}

      {diagList}

      {result.tests.length > 0 && (
        <ul className="tests">
          {result.tests.map((t) => (
            <li key={t.name} className={t.passed ? "ok" : "fail"}>
              <span>{t.passed ? "✓" : "✗"}</span> {pretty(t.name)}
              {!t.passed && t.output && <pre className="test-out">{t.output.replace(/^thread .*panicked at .*\n/m, "")}</pre>}
            </li>
          ))}
        </ul>
      )}

      {result.viz.map((v, k) =>
        v.kind === "plot" ? <Plot key={k} {...v} /> : v.kind === "images" ? <ImageGrid key={k} {...v} /> : null,
      )}

      {!result.compiled && result.diagnostics.length === 0 && result.log && <pre className="diag error">{result.log.slice(-4000)}</pre>}
    </div>
  );
}
