import { useState } from "react";

type IntType = "u8" | "i8" | "u16" | "i16" | "u32" | "i32";
type Mode = "debug" | "wrapping" | "checked" | "saturating";

const WIDTH: Record<IntType, number> = { u8: 8, i8: 8, u16: 16, i16: 16, u32: 32, i32: 32 };

const MODE_CODE: Record<Mode, (t: string, d: number) => string> = {
  debug: (_t, d) => `x ${d >= 0 ? "+" : "-"} ${Math.abs(d)}`,
  wrapping: (_t, d) => `x.wrapping_${d >= 0 ? "add" : "sub"}(${Math.abs(d)})`,
  checked: (_t, d) => `x.checked_${d >= 0 ? "add" : "sub"}(${Math.abs(d)})`,
  saturating: (_t, d) => `x.saturating_${d >= 0 ? "add" : "sub"}(${Math.abs(d)})`,
};

/** Interactive integer: click bits, step the value, and watch each overflow strategy. */
export default function Bits({ int = "u8", value = 250, title }: { int?: IntType; value?: number; title?: string }) {
  const [t, setT] = useState<IntType>(int);
  const [v, setV] = useState(value);
  const [mode, setMode] = useState<Mode>("wrapping");
  const [msg, setMsg] = useState<{ text: string; bad?: boolean } | null>(null);

  const n = WIDTH[t];
  const signed = t.startsWith("i");
  const mod = 2 ** n;
  const min = signed ? -(2 ** (n - 1)) : 0;
  const max = signed ? 2 ** (n - 1) - 1 : mod - 1;
  const raw = ((v % mod) + mod) % mod;
  const fromRaw = (r: number) => (signed && r >= 2 ** (n - 1) ? r - mod : r);

  const bits = Array.from({ length: n }, (_, i) => Math.floor(raw / 2 ** (n - 1 - i)) % 2);

  const toggle = (i: number) => {
    const weight = 2 ** (n - 1 - i);
    setV(fromRaw(bits[i] ? raw - weight : raw + weight));
    setMsg(null);
  };

  const step = (d: number) => {
    const r = v + d;
    const code = MODE_CODE[mode](t, d);
    if (r >= min && r <= max) {
      setV(r);
      setMsg({ text: mode === "checked" ? `${code}  →  Some(${r})` : `${code}  →  ${r}` });
      return;
    }
    switch (mode) {
      case "debug":
        setMsg({ text: `${code}  →  panic: attempt to ${d >= 0 ? "add" : "subtract"} with overflow  (release build: silently wraps)`, bad: true });
        break;
      case "wrapping": {
        const w = fromRaw(((r % mod) + mod) % mod);
        setV(w);
        setMsg({ text: `${code}  →  ${w}   (wrapped around, on purpose)` });
        break;
      }
      case "checked":
        setMsg({ text: `${code}  →  None   (you must handle it)`, bad: true });
        break;
      case "saturating": {
        const s = r > max ? max : min;
        setV(s);
        setMsg({ text: `${code}  →  ${s}   (clamped at the limit)` });
        break;
      }
    }
  };

  const changeType = (nt: IntType) => {
    setT(nt);
    const nn = WIDTH[nt];
    const nmin = nt.startsWith("i") ? -(2 ** (nn - 1)) : 0;
    const nmax = nt.startsWith("i") ? 2 ** (nn - 1) - 1 : 2 ** nn - 1;
    setV(Math.max(nmin, Math.min(nmax, v)));
    setMsg(null);
  };

  return (
    <div className="bits">
      {title && <div className="visual-title">{title}</div>}
      <div className="row gap">
        <div className="seg">
          {(Object.keys(WIDTH) as IntType[]).map((k) => (
            <button key={k} className={k === t ? "on" : ""} onClick={() => changeType(k)}>
              {k}
            </button>
          ))}
        </div>
        <div className="muted">
          range {min.toLocaleString()} … {max.toLocaleString()}
        </div>
      </div>
      <div className={`bit-row w${n}`}>
        {bits.map((b, i) => (
          <button
            key={i}
            className={`bit ${b ? "one" : ""} ${signed && i === 0 ? "sign" : ""}`}
            onClick={() => toggle(i)}
            title={signed && i === 0 ? `sign bit (weight −${2 ** (n - 1)})` : `bit ${n - 1 - i} (weight ${2 ** (n - 1 - i)})`}
          >
            {b}
          </button>
        ))}
      </div>
      <div className="row gap big-value">
        <span>
          x = <b>{v.toLocaleString()}</b>
        </span>
        <span className="muted">0x{raw.toString(16).toUpperCase().padStart(n / 4, "0")}</span>
      </div>
      <div className="row gap">
        <div className="seg">
          {(["debug", "wrapping", "checked", "saturating"] as Mode[]).map((m) => (
            <button key={m} className={m === mode ? "on" : ""} onClick={() => setMode(m)}>
              {m === "debug" ? "plain +" : m}
            </button>
          ))}
        </div>
        <button onClick={() => step(-10)}>−10</button>
        <button onClick={() => step(-1)}>−1</button>
        <button onClick={() => step(1)}>+1</button>
        <button onClick={() => step(10)}>+10</button>
      </div>
      {msg && <pre className={`bits-msg ${msg.bad ? "bad" : ""}`}>{msg.text}</pre>}
    </div>
  );
}
