import { useState } from "react";

interface Slot {
  name: string;
  value: string;
  type?: string;
  mut?: boolean;
  shadowed?: boolean;
  error?: boolean;
}
interface Step {
  line: number; // index into `code` lines highlighted at this step
  slots: Slot[];
  note?: string;
}

/** Step through code and watch the stack frame: new boxes, mutation, shadowing, errors. */
export default function Bindings({ title, code, steps }: { title?: string; code: string; steps: Step[] }) {
  const [i, setI] = useState(0);
  const step = steps[i];
  const lines = code.split("\n");

  return (
    <div className="bindings">
      {title && <div className="visual-title">{title}</div>}
      <div className="bindings-grid">
        <pre className="bind-code">
          {lines.map((l, k) => (
            <div key={k} className={`bl ${k === step.line ? "cur" : ""} ${k < step.line ? "past" : ""}`}>
              <span className="ln">{k + 1}</span>
              {l || " "}
            </div>
          ))}
        </pre>
        <div className="frame">
          <div className="frame-label">stack frame</div>
          {step.slots.map((s, k) => (
            <div
              key={`${i}-${k}`}
              className={`slot ${s.mut ? "mut" : ""} ${s.shadowed ? "shadowed" : ""} ${s.error ? "error" : ""}`}
            >
              <span className="slot-name">
                {s.mut && <span className="mut-tag">mut</span>}
                {s.name}
                {s.type && <span className="slot-type">: {s.type}</span>}
              </span>
              <span className="slot-val">{s.value}</span>
            </div>
          ))}
        </div>
      </div>
      {step.note && <div className="bind-note">{step.note}</div>}
      <div className="row gap">
        <button disabled={i === 0} onClick={() => setI(i - 1)}>
          ◀ step
        </button>
        <span className="muted">
          {i + 1} / {steps.length}
        </span>
        <button className="primary" disabled={i === steps.length - 1} onClick={() => setI(i + 1)}>
          step ▶
        </button>
      </div>
    </div>
  );
}
