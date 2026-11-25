/** Animated feedback-loop block diagram; labels can be mapped onto Rust code. */
export default function ControlLoop({
  controller = "controller",
  plant = "plant",
  sensor = "sensor",
  setpoint = "setpoint r",
  title,
}: {
  controller?: string;
  plant?: string;
  sensor?: string;
  setpoint?: string;
  title?: string;
}) {
  const loopPath = "M120,70 L200,70 M330,70 L410,70 M540,70 L600,70 L600,150 L470,150 M340,150 L150,150 L150,92";
  return (
    <div className="controlloop">
      {title && <div className="visual-title">{title}</div>}
      <svg viewBox="0 0 640 190" className="chart">
        <defs>
          <marker id="arr" viewBox="0 0 10 10" refX="9" refY="5" markerWidth="7" markerHeight="7" orient="auto">
            <path d="M0,0 L10,5 L0,10 z" className="arrowhead" />
          </marker>
        </defs>
        <text x={8} y={74} className="lbl">{setpoint}</text>
        <line x1={96} y1={70} x2={128} y2={70} className="wire" markerEnd="url(#arr)" />
        <circle cx={150} cy={70} r={20} className="sum" />
        <text x={150} y={75} className="lbl c">Σ</text>
        <text x={132} y={104} className="lbl small">−</text>
        <line x1={170} y1={70} x2={200} y2={70} className="wire" markerEnd="url(#arr)" />
        <rect x={200} y={45} width={130} height={50} rx={8} className="block ctrl" />
        <text x={265} y={75} className="lbl c">{controller}</text>
        <line x1={330} y1={70} x2={410} y2={70} className="wire" markerEnd="url(#arr)" />
        <text x={370} y={62} className="lbl small c">u</text>
        <rect x={410} y={45} width={130} height={50} rx={8} className="block plant" />
        <text x={475} y={75} className="lbl c">{plant}</text>
        <polyline points="540,70 600,70 600,150 470,150" className="wire" markerEnd="url(#arr)" fill="none" />
        <text x={608} y={110} className="lbl small">y</text>
        <rect x={340} y={128} width={130} height={44} rx={8} className="block sense" />
        <text x={405} y={155} className="lbl c">{sensor}</text>
        <polyline points="340,150 150,150 150,92" className="wire" markerEnd="url(#arr)" fill="none" />
        {[0, 1, 2].map((k) => (
          <circle key={k} r={4} className="pulse">
            <animateMotion dur="3s" begin={`${k}s`} repeatCount="indefinite" path={loopPath} />
          </circle>
        ))}
      </svg>
    </div>
  );
}
