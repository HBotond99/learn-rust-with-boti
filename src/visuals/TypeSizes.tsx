import { useState } from "react";

const TYPES: { name: string; bytes: number; note: string }[] = [
  { name: "bool", bytes: 1, note: "true / false" },
  { name: "u8 / i8", bytes: 1, note: "pixel, byte on the wire" },
  { name: "u16 / i16", bytes: 2, note: "12-bit ADC sample" },
  { name: "char", bytes: 4, note: "any Unicode scalar" },
  { name: "u32 / i32", bytes: 4, note: "timer ticks, native word on ESP32-C3" },
  { name: "f32", bytes: 4, note: "software-emulated on ESP32-C3 (no FPU)" },
  { name: "u64 / i64", bytes: 8, note: "microsecond timestamps" },
  { name: "f64", bytes: 8, note: "slow on any MCU without double FPU" },
  { name: "u128 / i128", bytes: 16, note: "rarely needed" },
];

/** How much of the board's RAM a sample buffer eats, per element type. */
export default function TypeSizes({ ramKb = 400, board = "ESP32-C3" }: { ramKb?: number; board?: string }) {
  const [sel, setSel] = useState(2);
  const [samples, setSamples] = useState(20000);
  const used = TYPES[sel].bytes * samples;
  const pct = (used / (ramKb * 1024)) * 100;

  return (
    <div className="typesizes">
      <div className="ts-list">
        {TYPES.map((t, k) => (
          <button key={t.name} className={`ts-row ${k === sel ? "on" : ""}`} onClick={() => setSel(k)}>
            <span className="ts-name">{t.name}</span>
            <span className="ts-bar">
              {Array.from({ length: t.bytes }, (_, b) => (
                <i key={b} />
              ))}
            </span>
            <span className="ts-bytes">{t.bytes} B</span>
            <span className="ts-note">{t.note}</span>
          </button>
        ))}
      </div>
      <label className="row gap">
        Buffer of <b>{samples.toLocaleString()}</b> × {TYPES[sel].name.split(" ")[0]}
        <input type="range" min={1000} max={120000} step={1000} value={samples} onChange={(e) => setSamples(+e.target.value)} />
      </label>
      <div className="ram">
        <div className={`ram-fill ${pct > 100 ? "over" : pct > 60 ? "warn" : ""}`} style={{ width: `${Math.min(100, pct)}%` }} />
        <span className="ram-label">
          {(used / 1024).toFixed(1)} KB of {ramKb} KB {board} SRAM ({pct.toFixed(0)}%){pct > 100 ? " — does not fit!" : ""}
        </span>
      </div>
    </div>
  );
}
