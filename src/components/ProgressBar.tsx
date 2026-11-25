import { Chapter } from "../course";

interface Props {
  chapters: Chapter[];
  completed: Record<string, string>;
  current?: string;
}

/** Book progress: one segment per chapter, width proportional to its concept count. */
export default function ProgressBar({ chapters, completed, current }: Props) {
  const total = chapters.reduce((n, c) => n + c.concepts.length, 0);
  const done = chapters.reduce((n, c) => n + c.concepts.filter((x) => completed[x.id]).length, 0);
  const pct = total ? Math.round((done / total) * 100) : 0;

  return (
    <div className="progress">
      <div className="progress-track">
        {chapters.map((ch) => {
          const chDone = ch.concepts.filter((x) => completed[x.id]).length;
          const isCurrent = ch.concepts.some((x) => x.id === current);
          return (
            <div
              key={ch.number}
              className={`progress-seg ${isCurrent ? "current" : ""}`}
              style={{ flexGrow: ch.concepts.length }}
              title={`Ch ${ch.number} · ${ch.title}: ${chDone}/${ch.concepts.length}`}
            >
              <div className="progress-fill" style={{ width: `${(chDone / ch.concepts.length) * 100}%` }} />
            </div>
          );
        })}
      </div>
      <div className="progress-label">
        <b>{pct}%</b> of the book · {done}/{total} concepts
      </div>
    </div>
  );
}
