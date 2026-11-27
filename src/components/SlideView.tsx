import { useEffect } from "react";
import Markdown from "./Markdown";

interface Props {
  slides: string[];
  index: number;
  onIndex: (i: number) => void;
  finishLabel: string;
  onFinish: () => void;
}

export default function SlideView({ slides, index, onIndex, finishLabel, onFinish }: Props) {
  const last = index >= slides.length - 1;

  useEffect(() => {
    const onKey = (e: KeyboardEvent) => {
      const t = e.target as HTMLElement;
      if (t.closest("input, textarea, .monaco-editor, select")) return;
      if (e.key === "ArrowRight" || e.key === "PageDown") {
        if (!last) onIndex(index + 1);
      } else if (e.key === "ArrowLeft" || e.key === "PageUp") {
        if (index > 0) onIndex(index - 1);
      }
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, [index, last, onIndex]);

  return (
    <div className="slides">
      <div className="slide" key={index}>
        <Markdown text={slides[index] ?? ""} />
        {last && (
          // the end of the lesson: one clear next step, centred under the recap
          <div className="slide-finish">
            <button className="primary big" onClick={onFinish} autoFocus>
              {finishLabel}
            </button>
          </div>
        )}
      </div>
      <div className="slide-nav">
        <button disabled={index === 0} onClick={() => onIndex(index - 1)}>
          ◀ Back
        </button>
        <div className="slide-dots">
          {slides.map((_, i) => (
            <button
              key={i}
              className={`sd ${i === index ? "on" : ""} ${i < index ? "seen" : ""}`}
              onClick={() => onIndex(i)}
              title={`Slide ${i + 1}`}
            />
          ))}
          <span className="slide-count">
            {index + 1} / {slides.length}
          </span>
        </div>
        {last ? (
          <span className="nav-placeholder" aria-hidden />
        ) : (
          <button className="primary" onClick={() => onIndex(index + 1)}>
            Next ▶
          </button>
        )}
      </div>
    </div>
  );
}
