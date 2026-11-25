import { useMemo, useState } from "react";
import Plot from "./Plot";

/** On/off heater with a hysteresis band — drag the band to zero and count relay clicks. */
export default function Thermostat({ setpoint = 21 }: { setpoint?: number }) {
  const [band, setBand] = useState(1.0);
  const [noise, setNoise] = useState(0.15);

  const { temp, heater, switches } = useMemo(() => {
    let t = 17, on = false, switches = 0;
    let seed = 7;
    const rand = () => ((seed = (seed * 1103515245 + 12345) % 2147483648) / 2147483648) - 0.5;
    const temp: number[] = [], heater: number[] = [];
    for (let k = 0; k < 400; k++) {
      const measured = t + rand() * 2 * noise;
      const next: boolean = measured < setpoint - band / 2 ? true : measured > setpoint + band / 2 ? false : on;
      if (next !== on) switches++;
      on = next;
      t += (on ? 0.08 : 0) - 0.02 * (t - 12) * 0.1;
      temp.push(+measured.toFixed(2));
      heater.push(on ? setpoint - 3 : setpoint - 4);
    }
    return { temp, heater, switches };
  }, [band, noise, setpoint]);

  return (
    <div className="thermostat">
      <div className="row gap">
        <label>
          hysteresis band <b>{band.toFixed(1)} °C</b>
          <input type="range" min={0} max={3} step={0.1} value={band} onChange={(e) => setBand(+e.target.value)} />
        </label>
        <label>
          sensor noise <b>±{noise.toFixed(2)} °C</b>
          <input type="range" min={0} max={0.5} step={0.01} value={noise} onChange={(e) => setNoise(+e.target.value)} />
        </label>
        <span className={`pill ${switches > 40 ? "bad" : "good"}`}>relay switched {switches}×</span>
      </div>
      <Plot
        series={[
          { name: "measured temperature °C", data: temp },
          { name: "heater (high = on)", data: heater, step: true },
        ]}
        hlines={[
          { y: setpoint + band / 2, label: "switch off" },
          { y: setpoint - band / 2, label: "switch on" },
        ]}
        xLabel="time (samples)"
        height={220}
      />
    </div>
  );
}
