interface Series {
  name: string;
  data: (number | null)[]; // null = gap (line breaks)
  step?: boolean;
}

const COLORS = ["var(--c1)", "var(--c2)", "var(--c3)", "var(--c4)"];

/** Minimal dependency-free line plot (used by slides and by task visual output). */
export default function Plot({
  title,
  xLabel,
  yLabel,
  series,
  hlines = [],
  xRange,
  height = 240,
}: {
  title?: string;
  xLabel?: string;
  yLabel?: string;
  series: Series[];
  hlines?: { y: number; label?: string }[];
  /** x value of the first and last point: shows numbers under the x axis */
  xRange?: [number, number];
  height?: number;
}) {
  const W = 640, H = height, L = 48, R = 12, T = 12, B = 30;
  const all = series
    .flatMap((s) => s.data)
    .filter((v): v is number => v !== null && isFinite(v))
    .concat(hlines.map((h) => h.y));
  let lo = Math.min(...all), hi = Math.max(...all);
  if (!isFinite(lo) || !isFinite(hi)) { lo = 0; hi = 1; }
  if (hi === lo) { hi += 1; lo -= 1; }
  const pad = (hi - lo) * 0.08;
  lo -= pad; hi += pad;
  const n = Math.max(...series.map((s) => s.data.length), 2);
  const x = (i: number) => L + (i / (n - 1)) * (W - L - R);
  const y = (v: number) => T + (1 - (v - lo) / (hi - lo)) * (H - T - B);

  const path = (s: Series) => {
    let d = "";
    let prev: number | null = null;
    s.data.forEach((v, i) => {
      if (v === null || !isFinite(v)) {
        prev = null; // gap: next point starts a new segment
        return;
      }
      const px = x(i).toFixed(1);
      if (prev === null) d += `M${px},${y(v).toFixed(1)}`;
      else if (s.step) d += `L${px},${y(prev).toFixed(1)}L${px},${y(v).toFixed(1)}`;
      else d += `L${px},${y(v).toFixed(1)}`;
      prev = v;
    });
    return d;
  };

  const ticks = 4;
  return (
    <div className="plot">
      {title && <div className="visual-title">{title}</div>}
      <svg viewBox={`0 0 ${W} ${H}`} className="chart">
        {Array.from({ length: ticks + 1 }, (_, k) => {
          const v = lo + ((hi - lo) * k) / ticks;
          return (
            <g key={k}>
              <line x1={L} x2={W - R} y1={y(v)} y2={y(v)} className="grid" />
              <text x={L - 6} y={y(v) + 4} className="tick r">
                {Math.abs(v) >= 100 ? v.toFixed(0) : v.toFixed(1)}
              </text>
            </g>
          );
        })}
        {xRange &&
          Array.from({ length: 5 }, (_, k) => {
            const v = xRange[0] + ((xRange[1] - xRange[0]) * k) / 4;
            const px = L + (k / 4) * (W - L - R);
            return (
              <text key={`x${k}`} x={px} y={H - B + 13} className={`tick ${k === 0 ? "" : k === 4 ? "r" : "c"}`}>
                {Math.abs(v) >= 100 || Number.isInteger(v) ? v.toFixed(0) : v.toFixed(2)}
              </text>
            );
          })}
        <line x1={L} x2={L} y1={T} y2={H - B} className="axis" />
        <line x1={L} x2={W - R} y1={H - B} y2={H - B} className="axis" />
        {hlines.map((h, k) => (
          <g key={k}>
            <line x1={L} x2={W - R} y1={y(h.y)} y2={y(h.y)} className="hline" />
            {h.label && <text x={W - R - 4} y={y(h.y) - 4} className="tick r">{h.label}</text>}
          </g>
        ))}
        {series.map((s, k) => (
          <path key={s.name} d={path(s)} fill="none" stroke={COLORS[k % COLORS.length]} strokeWidth={1.8} />
        ))}
        {xLabel && <text x={(L + W) / 2} y={H - 6} className="tick c">{xLabel}</text>}
        {yLabel && <text x={L + 6} y={T + 10} className="tick">{yLabel}</text>}
      </svg>
      <div className="legend-row">
        {series.map((s, k) => (
          <span key={s.name}>
            <i style={{ background: COLORS[k % COLORS.length] }} /> {s.name}
          </span>
        ))}
      </div>
    </div>
  );
}
