import { useEffect, useRef, useState } from "react";
import { Concept } from "../course";
import { Diagnostic, RunResult, VizData } from "../backend";
import Plot from "../visuals/Plot";
import ImageGrid from "../visuals/ImageGrid";

/** What the interactive ▶ Run console shows. */
export interface SliderDef {
  name: string;
  min: number;
  max: number;
  default: number;
  value: number;
}

export interface ConsoleState {
  chunks: { stream: "stdout" | "stderr" | "stdin" | "info"; text: string }[];
  /** charts the program drew with boti::chart(…).show() */
  visuals: VizData[];
  /** sliders the program asked for with boti::slider(…) */
  sliders: SliderDef[];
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
  /** a slider moved: run the program again with this value */
  onSlider: (name: string, value: number) => void;
  onSlidersReset: () => void;
  /** true while a slider-started rerun compiles: keep showing the last output without dimming it */
  live: boolean;
  needsMain: boolean;
  onAddMain: () => void;
  /** set when main() is still the "Hello from Boti!" stub and the lesson has an example main() */
  onExampleMain?: () => void;
  result: RunResult | null;
  error: string | null;
  onJump: (line: number, col: number) => void;
  /** the learner's code, to name the function a panic happened in */
  code: string;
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

/** Where a panic happened in the learner's code, and which function that is. */
function findPanic(cons: ConsoleState, code: string) {
  const err = cons.chunks.filter((c) => c.stream === "stderr").map((c) => c.text).join("");
  const m = /panicked at src[\\/]main\.rs:(\d+):(\d+):\r?\n([^\r\n]*)/.exec(err);
  if (!m) return null;
  const line = Number(m[1]);
  const lines = code.split("\n");
  if (line > lines.length) return null; // inside code the app added
  // walk up to the enclosing `fn name`, and to an `impl Type` around it (for `Type::name`)
  let fnName = "";
  let k = line - 1;
  for (; k >= 0; k--) {
    const f = /\bfn\s+([A-Za-z_]\w*)/.exec(lines[k]);
    if (f) {
      fnName = f[1];
      break;
    }
  }
  if (fnName && /^\s/.test(lines[k] ?? "")) {
    for (let j = k - 1; j >= 0; j--) {
      if (/^\}/.test(lines[j])) break; // left the block: not a method
      const im = /^impl\b(?:<[^>]*>)?\s+(?:[\w:<>, ]+\s+for\s+)?([A-Za-z_]\w*)/.exec(lines[j]);
      if (im) {
        fnName = `${im[1]}::${fnName}`;
        break;
      }
    }
  }
  return { line, col: Number(m[2]), message: m[3], fnName, todo: m[3].startsWith("not yet implemented") };
}

/** Explains a panic in plain words, with a button to jump to the line. */
function PanicHelp({ cons, code, onJump }: { cons: ConsoleState; code: string; onJump: (line: number, col: number) => void }) {
  const p = findPanic(cons, code);
  if (!p) return null;
  const name = p.fnName ? <code>{p.fnName}</code> : "a function";
  return (
    <div className={`panic-help ${p.todo ? "todo" : ""}`}>
      {p.todo ? (
        <span>
          ✏️ Next step: write {name}. The program got as far as line {p.line}, where it still says{" "}
          <code>todo!()</code>, and stopped there. Everything before it ran. That isn't an error in your code.
        </span>
      ) : (
        <span>
          💥 Your program panicked in {name} at line {p.line}: <b>{p.message}</b>
        </span>
      )}
      <button className="small" onClick={() => onJump(p.line, p.col)}>
        Go to line {p.line}
      </button>
    </div>
  );
}

const fmt = (v: number, step: number) => v.toFixed(Math.max(0, Math.min(6, -Math.floor(Math.log10(step)))));

/** The sliders a program declared with boti::slider(); moving one runs the program again. */
function Sliders({ sliders, onSlider, onReset }: { sliders: SliderDef[]; onSlider: (name: string, v: number) => void; onReset: () => void }) {
  const [drag, setDrag] = useState<Record<string, number>>({});
  if (sliders.length === 0) return null;
  const changed = sliders.some((s) => s.value !== s.default);
  return (
    <div className="sliders">
      <div className="sliders-head">
        <span>Try other values — the program runs again when you move a slider</span>
        {changed && (
          <button className="link-btn" onClick={onReset}>
            reset all
          </button>
        )}
      </div>
      {sliders.map((s) => {
        const step = (s.max - s.min) / 200 || 1;
        const v = drag[s.name] ?? s.value;
        return (
          <label key={s.name} className="slider-row">
            <span className="slider-name">{s.name}</span>
            <input
              type="range"
              min={s.min}
              max={s.max}
              step={step}
              value={v}
              onChange={(e) => {
                const nv = Number(e.target.value);
                setDrag((d) => ({ ...d, [s.name]: nv }));
                onSlider(s.name, nv);
              }}
              onPointerUp={() => setDrag((d) => { const { [s.name]: _, ...rest } = d; return rest; })}
              onKeyUp={() => setDrag((d) => { const { [s.name]: _, ...rest } = d; return rest; })}
            />
            <span className="slider-val">{fmt(v, step)}</span>
          </label>
        );
      })}
    </div>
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
  onSlider,
  onSlidersReset,
  live,
  needsMain,
  onAddMain,
  onExampleMain,
  result,
  error,
  onJump,
  code,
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
          <code>main</code> that calls them and prints the results with <code>println!</code>. The button below adds an
          example <code>main</code> that already calls every function of this task — change its values freely. The
          checker ignores <code>main</code>, so you can leave it in.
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
      <div className={`results ${running && !live ? "stale" : ""}`}>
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
          ) : findPanic(cons, code)?.todo ? (
            <span className="pill warn">✏️ stopped at a todo!() — write that function next</span>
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
        {cons && !cons.running && <PanicHelp cons={cons} code={code} onJump={onJump} />}
        {cons && <Sliders sliders={cons.sliders} onSlider={onSlider} onReset={onSlidersReset} />}
        {cons?.visuals.map((v, k) =>
          v.kind === "plot" ? <Plot key={k} {...v} /> : v.kind === "images" ? <ImageGrid key={k} {...v} /> : null,
        )}
        {cons && (cons.chunks.length > 0 || cons.running || cons.visuals.length === 0) && (
          <Console cons={cons} onInput={onInput} onEof={onEof} />
        )}
        <div className="run-foot">
          {onExampleMain ? (
            <>
              <span>
                Your <code>main()</code> only prints a greeting, so none of your functions ran.
              </span>
              <button className="small primary" onClick={onExampleMain}>
                Use the example main() that calls them
              </button>
            </>
          ) : (
            <span>
              <b>▶ Run</b> runs only <code>fn main()</code> — call your functions there to see their results.{" "}
              <b>✓ Check solution</b> tests them against the task.
            </span>
          )}
        </div>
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
