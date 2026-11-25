import { useState } from "react";
import { Chapter } from "../course";
import Markdown from "./Markdown";

interface Props {
  chapters: Chapter[];
  completed: Record<string, string>;
  notes: Record<string, string>;
  onOpen: (id: string) => void;
}

/** Fills up as concepts are completed. Your own note for a concept is shown with its entries. */
export default function CheatSheet({ chapters, completed, notes, onOpen }: Props) {
  const [q, setQ] = useState("");
  const query = q.trim().toLowerCase();

  const unlocked = chapters.flatMap((ch) => ch.concepts).filter((c) => completed[c.id] && c.cheats.length > 0);
  const lockedCount = chapters
    .flatMap((ch) => ch.concepts)
    .filter((c) => !completed[c.id])
    .reduce((n, c) => n + Math.max(c.cheats.length, 1), 0);

  const matches = (s: string) => s.toLowerCase().includes(query);

  return (
    <div className="cheats">
      <input className="search" placeholder="Search syntax, e.g. wrapping, loop, const…" value={q} onChange={(e) => setQ(e.target.value)} />
      {unlocked.length === 0 && (
        <div className="muted pad">
          Your cheat sheet is empty. Finish a concept's task and its syntax lands here, together with your own notes.
        </div>
      )}
      {unlocked.map((c) => {
        const entries = c.cheats.filter((e) => !query || matches(e.title) || matches(e.code) || matches(e.explain));
        const note = notes[c.id]?.trim();
        if (entries.length === 0 && !(note && query && matches(note))) return null;
        return (
          <section key={c.id} className="cheat-group">
            <button className="cheat-group-head" onClick={() => onOpen(c.id)} title="Open lesson">
              Ch {c.chapter} · {c.title}
            </button>
            {entries.map((e) => (
              <div key={e.title} className="cheat">
                <div className="cheat-title">{e.title}</div>
                <Markdown text={"```rust\n" + e.code + "\n```"} />
                <div className="cheat-explain">{e.explain}</div>
                {e.embedded && <div className="cheat-embedded">⚙ {e.embedded}</div>}
              </div>
            ))}
            {note && (
              <div className="cheat-note">
                <div className="cheat-note-label">📝 my note</div>
                <Markdown text={note} />
              </div>
            )}
          </section>
        );
      })}
      {lockedCount > 0 && <div className="locked muted">🔒 about {lockedCount} more entries unlock as you progress</div>}
    </div>
  );
}
