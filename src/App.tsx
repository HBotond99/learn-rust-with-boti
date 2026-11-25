import { useEffect, useMemo, useRef, useState } from "react";
import { allConcepts, chapters, courseTitle, findConcept } from "./course";
import { AppState, emptyState, loadState, saveState, toolchainVersion } from "./backend";
import ProgressBar from "./components/ProgressBar";
import Sidebar from "./components/Sidebar";
import SlideView from "./components/SlideView";
import TaskView from "./components/TaskView";
import CheatSheet from "./components/CheatSheet";
import NotesPanel from "./components/NotesPanel";

type SideTab = "cheats" | "notes";

export default function App() {
  const [state, setState] = useState<AppState | null>(null);
  const [toolchain, setToolchain] = useState("");
  const [sideTab, setSideTab] = useState<SideTab>("cheats");
  const [sideOpen, setSideOpen] = useState(true);
  const saveTimer = useRef<number | undefined>(undefined);

  useEffect(() => {
    loadState().then((s) => {
      const firstAvailable = allConcepts.find((c) => c.available)?.id;
      setState({ ...s, current: findConcept(s.current)?.available ? s.current : firstAvailable });
    });
    toolchainVersion().then(setToolchain);
  }, []);

  // Debounced persistence: every change is saved ~0.4 s after the last edit.
  useEffect(() => {
    if (!state) return;
    window.clearTimeout(saveTimer.current);
    saveTimer.current = window.setTimeout(() => saveState(state), 400);
  }, [state]);

  const concept = useMemo(() => findConcept(state?.current), [state?.current]);

  if (!state) return <div className="loading">Loading…</div>;
  const s: AppState = state ?? emptyState;
  const update = (fn: (prev: AppState) => AppState) => setState((p) => (p ? fn(p) : p));

  const view = concept?.task ? (s.view ?? "slides") : "slides";
  const slideIndex = concept ? (s.slideIndex[concept.id] ?? 0) : 0;
  const isDone = concept ? !!s.completed[concept.id] : false;

  const select = (id: string) => update((p) => ({ ...p, current: id, view: "slides" }));
  const markComplete = (id: string) =>
    update((p) => (p.completed[id] ? p : { ...p, completed: { ...p.completed, [id]: new Date().toISOString() } }));
  // Un-complete: drops the ✓ (and its cheat-sheet entries). Notes and code drafts are kept.
  const unmark = (ids: string[]) =>
    update((p) => {
      const completed = { ...p.completed };
      ids.forEach((id) => delete completed[id]);
      return { ...p, completed };
    });

  const nextConcept = () => {
    if (!concept) return undefined;
    const i = allConcepts.findIndex((c) => c.id === concept.id);
    return allConcepts.slice(i + 1).find((c) => c.available);
  };

  return (
    <div className={`app ${sideOpen ? "" : "side-closed"}`}>
      <header className="topbar">
        <div className="brand">
          <span className="crab">🦀</span>
          <span>{courseTitle}</span>
        </div>
        <ProgressBar chapters={chapters} completed={s.completed} current={concept?.id} />
        <div className="toolchain" title={toolchain}>
          {toolchain.split(" ").slice(0, 2).join(" ")}
        </div>
      </header>

      <Sidebar chapters={chapters} current={concept?.id} completed={s.completed} onSelect={select} onUnmark={unmark} />

      <main className="lesson">
        {concept ? (
          <>
            <div className="lesson-head">
              <div>
                <div className="eyebrow">
                  Chapter {concept.chapter} · {concept.chapterTitle}
                </div>
                <h1>
                  {concept.title} {isDone && (
                    <span className="done-badge">
                      ✓ completed
                      <button className="link-btn" onClick={() => unmark([concept.id])} title="Remove the ✓ for this concept (your notes and code stay)">
                        undo
                      </button>
                    </span>
                  )}
                </h1>
              </div>
              <div className="mode-switch">
                <button className={view === "slides" ? "active" : ""} onClick={() => update((p) => ({ ...p, view: "slides" }))}>
                  Slides
                </button>
                {concept.task && (
                  <button className={view === "task" ? "active" : ""} onClick={() => update((p) => ({ ...p, view: "task" }))}>
                    Task
                  </button>
                )}
              </div>
            </div>

            {view === "slides" ? (
              <SlideView
                key={concept.id}
                slides={concept.slides}
                index={Math.min(slideIndex, concept.slides.length - 1)}
                onIndex={(i) => update((p) => ({ ...p, slideIndex: { ...p.slideIndex, [concept.id]: i } }))}
                finishLabel={concept.task ? "Start the task →" : isDone ? "Next lesson →" : "Mark complete ✓"}
                onFinish={() => {
                  if (concept.task) update((p) => ({ ...p, view: "task" }));
                  else {
                    markComplete(concept.id);
                    const n = nextConcept();
                    if (isDone && n) select(n.id);
                  }
                }}
              />
            ) : (
              concept.task && (
                <TaskView
                  key={concept.id}
                  conceptId={concept.id}
                  task={concept.task}
                  code={s.drafts[concept.id] ?? concept.task.starter}
                  onCode={(code) => update((p) => ({ ...p, drafts: { ...p.drafts, [concept.id]: code } }))}
                  done={isDone}
                  onPassed={() => markComplete(concept.id)}
                  next={nextConcept()}
                  onNext={(id) => select(id)}
                />
              )
            )}
          </>
        ) : (
          <div className="empty">No lessons available yet.</div>
        )}
      </main>

      <aside className="side">
        <div className="side-tabs">
          <button className={sideTab === "cheats" ? "active" : ""} onClick={() => setSideTab("cheats")}>
            Cheat sheet
          </button>
          <button className={sideTab === "notes" ? "active" : ""} onClick={() => setSideTab("notes")}>
            My notes
          </button>
          <button className="collapse" title="Hide panel" onClick={() => setSideOpen(false)}>
            ⇥
          </button>
        </div>
        {sideTab === "cheats" ? (
          <CheatSheet chapters={chapters} completed={s.completed} notes={s.notes} onOpen={select} />
        ) : (
          <NotesPanel
            concept={concept}
            notes={s.notes}
            onChange={(id, text) => update((p) => ({ ...p, notes: { ...p.notes, [id]: text } }))}
            onOpen={select}
          />
        )}
      </aside>
      {!sideOpen && (
        <button className="side-reopen" onClick={() => setSideOpen(true)} title="Show cheat sheet & notes">
          ⇤ Cheat sheet
        </button>
      )}
    </div>
  );
}
