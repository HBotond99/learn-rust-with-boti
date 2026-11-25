import { Concept } from "../course";
import { Diagnostic, RunResult } from "../backend";
import Plot from "../visuals/Plot";
import ImageGrid from "../visuals/ImageGrid";

interface Props {
  running: boolean;
  mode: "test" | "run";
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

export default function ResultsPanel({ running, mode, needsMain, onAddMain, result, error, onJump, next, onNext }: Props) {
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
    const p = result.program;
    return (
      <div className={`results ${running ? "stale" : ""}`}>
        <div className="results-head">
          {result.timed_out ? (
            <span className="pill bad">⏱ compiling timed out</span>
          ) : !result.compiled ? (
            <span className="pill bad">✗ does not compile — {errors.length} error{errors.length === 1 ? "" : "s"}</span>
          ) : !p ? (
            <span className="pill bad">✗ no program was built</span>
          ) : p.timed_out ? (
            <span className="pill bad">⏱ stopped after 10 s — is there an endless loop?</span>
          ) : p.exit_code === 0 ? (
            <span className="pill good">▶ finished (exit code 0)</span>
          ) : (
            <span className="pill bad">
              ✗ {p.stderr.includes("panicked") ? "panicked" : "failed"} (exit code {p.exit_code ?? "?"})
            </span>
          )}
          <span className="muted">{(result.duration_ms / 1000).toFixed(1)} s</span>
        </div>
        {diagList}
        {p && (
          <div className="console">
            <div className="console-title">Output</div>
            {p.stdout || p.stderr ? (
              <>
                {p.stdout && <pre className="console-out">{p.stdout}</pre>}
                {p.stderr && <pre className="console-err">{p.stderr}</pre>}
              </>
            ) : (
              <pre className="console-out muted">{"(nothing printed — use println!(\"{}\", value) to see values)"}</pre>
            )}
          </div>
        )}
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
