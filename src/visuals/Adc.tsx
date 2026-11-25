import { useState } from "react";

/** Analog sine vs. what an N-bit ADC actually reports. */
export default function Adc({ bits: initialBits = 3, vref = 3300 }: { bits?: number; vref?: number }) {
  const [bits, setBits] = useState(initialBits);
  const levels = 2 ** bits;
  const maxRaw = levels - 1;
  const lsb = vref / maxRaw;
  const W = 620, H = 220, P = 34;
  const N = 400;

  const analog = (i: number) => vref * (0.5 + 0.42 * Math.sin((i / N) * Math.PI * 4) + 0.04 * Math.sin((i / N) * Math.PI * 23));
  const x = (i: number) => P + (i / N) * (W - P - 8);
  const y = (mv: number) => H - P - (mv / vref) * (H - 2 * P + 10);

  let analogPath = "";
  let quantPath = "";
  for (let i = 0; i <= N; i++) {
    const a = analog(i);
    const raw = Math.round((a / vref) * maxRaw);
    const q = raw * lsb;
    analogPath += `${i ? "L" : "M"}${x(i).toFixed(1)},${y(a).toFixed(1)}`;
    quantPath += `${i ? "L" : "M"}${x(i).toFixed(1)},${y(q).toFixed(1)}`;
  }
  const product = maxRaw * vref;

  return (
    <div className="adc">
      <div className="row gap">
        <label>
          ADC resolution: <b>{bits} bit</b>
          <input type="range" min={1} max={12} value={bits} onChange={(e) => setBits(+e.target.value)} />
        </label>
        <span className="muted">
          {levels} levels · 1 LSB = <b>{lsb.toFixed(lsb < 10 ? 2 : 0)} mV</b>
        </span>
      </div>
      <svg viewBox={`0 0 ${W} ${H}`} className="chart">
        {levels <= 64 &&
          Array.from({ length: levels }, (_, k) => (
            <line key={k} x1={P} x2={W - 8} y1={y(k * lsb)} y2={y(k * lsb)} className="grid" />
          ))}
        <line x1={P} x2={P} y1={8} y2={H - P + 4} className="axis" />
        <line x1={P} x2={W - 8} y1={H - P + 4} y2={H - P + 4} className="axis" />
        <text x={4} y={y(vref) + 4} className="tick">{vref}</text>
        <text x={4} y={y(0) + 4} className="tick">0 mV</text>
        <path d={analogPath} className="line analog" />
        <path d={quantPath} className="line quant" />
        <text x={W - 150} y={20} className="legend analog">— real voltage</text>
        <text x={W - 150} y={36} className="legend quant">— ADC reading</text>
      </svg>
      <div className="formula">
        <code>mV = raw × {vref} / {maxRaw}</code> → biggest intermediate value {maxRaw} × {vref} ={" "}
        <b>{product.toLocaleString()}</b>{" "}
        {product > 65535 ? (
          <span className="bad">does not fit in u16 (max 65 535) → compute in u32</span>
        ) : (
          <span className="good">fits in u16</span>
        )}
      </div>
    </div>
  );
}
