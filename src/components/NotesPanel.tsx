import { Concept, findConcept } from "../course";

interface Props {
  concept?: Concept;
  notes: Record<string, string>;
  onChange: (id: string, text: string) => void;
  onOpen: (id: string) => void;
}

/** A personal Markdown note per concept; notes also appear inside the cheat sheet. */
export default function NotesPanel({ concept, notes, onChange, onOpen }: Props) {
  const others = Object.entries(notes).filter(([id, t]) => id !== concept?.id && t.trim());

  return (
    <div className="notes">
      {concept && (
        <>
          <div className="notes-for">
            Note for <b>{concept.title}</b>
          </div>
          <textarea
            value={notes[concept.id] ?? ""}
            placeholder={"Write it in your own words…\n\nMarkdown works: `code`, **bold**, - lists.\nSaved automatically, and shown in your cheat sheet."}
            onChange={(e) => onChange(concept.id, e.target.value)}
          />
        </>
      )}
      {others.length > 0 && (
        <div className="other-notes">
          <div className="muted">Other notes</div>
          {others.map(([id, text]) => {
            const c = findConcept(id);
            return (
              <button key={id} className="note-link" onClick={() => onOpen(id)}>
                <b>{c ? `Ch ${c.chapter} · ${c.title}` : id}</b>
                <span>{text.trim().split("\n")[0].slice(0, 80)}</span>
              </button>
            );
          })}
        </div>
      )}
    </div>
  );
}
