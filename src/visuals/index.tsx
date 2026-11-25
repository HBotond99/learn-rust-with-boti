import { ReactNode } from "react";
import Bits from "./Bits";
import Adc from "./Adc";
import Bindings from "./Bindings";
import TypeSizes from "./TypeSizes";
import ControlLoop from "./ControlLoop";
import Thermostat from "./Thermostat";
import Plot from "./Plot";
import ImageGrid from "./ImageGrid";

/* eslint-disable @typescript-eslint/no-explicit-any */
const registry: Record<string, (p: any) => ReactNode> = {
  bits: Bits,
  adc: Adc,
  bindings: Bindings,
  typesizes: TypeSizes,
  controlloop: ControlLoop,
  thermostat: Thermostat,
  plot: Plot,
  images: ImageGrid,
};

/** Render a ```visual block. The JSON's "type" picks the component; the rest are its props. */
export function renderVisual(json: string): ReactNode {
  let spec: any;
  try {
    spec = JSON.parse(json);
  } catch (e) {
    return <div className="visual-error">Invalid visual JSON: {String(e)}</div>;
  }
  const Comp = registry[spec.type ?? spec.kind];
  if (!Comp) return <div className="visual-error">Unknown visual type “{spec.type}”</div>;
  return (
    <div className="visual">
      <Comp {...spec} />
    </div>
  );
}
