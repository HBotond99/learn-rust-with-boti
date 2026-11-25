import { useState } from "react";
import { Chapter } from "../course";

interface Props {
  chapters: Chapter[];
  current?: string;
  completed: Record<string, string>;
  onSelect: (id: string) => void;
  onUnmark: (ids: string[]) => void;
}

export default function Sidebar({ chapters, current, completed, onSelect, onUnmark }: Props) {
  const currentChapter = chapters.find((c) => c.concepts.some((x) => x.id === current))?.number;
  const [open, setOpen] = useState<Record<number, boolean>>({});

  return (
    <nav className="sidebar">
      {chapters.map((ch) => {
        const isOpen = open[ch.number] ?? ch.number === currentChapter;
        const done = ch.concepts.filter((x) => completed[x.id]).length;
        const anyAvailable = ch.concepts.some((x) => x.available);
        return (
          <div key={ch.number} className={`chapter ${anyAvailable ? "" : "soon"}`}>
            <button className="chapter-head" onClick={() => setOpen({ ...open, [ch.number]: !isOpen })}>
              <span className="ch-num">{ch.number}</span>
              <span className="ch-title">{ch.title}</span>
              <span className="ch-count">
                {done === ch.concepts.length ? "✓" : `${done}/${ch.concepts.length}`}
              </span>
            </button>
            {isOpen && (
              <div className="chapter-body">
                <div className="ch-theme">{ch.theme}</div>
                {ch.concepts.map((c) => (
                  <button
                    key={c.id}
                    className={`concept ${c.id === current ? "active" : ""} ${completed[c.id] ? "done" : ""}`}
                    disabled={!c.available}
                    onClick={() => onSelect(c.id)}
                    title={c.available ? c.title : "Coming soon"}
                  >
                    <span className="dot">{completed[c.id] ? "✓" : c.available ? "○" : "·"}</span>
                    {c.title}
                    {!c.available && <span className="soon-tag">soon</span>}
                  </button>
                ))}
                {done > 0 && (
                  <button
                    className="link-btn ch-reset"
                    onClick={() => {
                      if (confirm(`Mark all of chapter ${ch.number} as not done? Your notes and code are kept.`))
                        onUnmark(ch.concepts.map((x) => x.id));
                    }}
                  >
                    ↺ Mark chapter as not done
                  </button>
                )}
              </div>
            )}
          </div>
        );
      })}
    </nav>
  );
}
