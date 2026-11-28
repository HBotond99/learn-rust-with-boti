// Loads the course outline and lesson content at build time (Vite glob imports).
//
// A lesson lives in  content/lessons/<concept-id>/  and may contain:
//   slides.md        slides separated by a line containing only `---`
//   cheatsheet.json  entries that unlock when the concept is completed
//   task.md          the programming task description        (optional)
//   starter.rs       code the learner starts from             (optional)
//   check.rs         hidden integration tests run by cargo    (optional)
//   demo.rs          example fn main() calling the task's functions, for ▶ Run (optional)

import courseJson from "../content/course.json";

export interface CheatEntry {
  title: string;
  code: string;
  explain: string;
  embedded?: string;
}

export interface Task {
  description: string;
  starter: string;
  check: string;
  /** example `fn main()` that calls the task's functions (demo.rs); "Add a main()" inserts it */
  demo?: string;
}

export interface Concept {
  id: string;
  title: string;
  chapter: number;
  chapterTitle: string;
  available: boolean;
  slides: string[];
  cheats: CheatEntry[];
  task?: Task;
}

export interface Chapter {
  number: number;
  title: string;
  theme: string;
  concepts: Concept[];
}

const files = import.meta.glob("/content/lessons/*/*", {
  query: "?raw",
  import: "default",
  eager: true,
}) as Record<string, string>;

function lessonFile(id: string, name: string): string | undefined {
  return files[`/content/lessons/${id}/${name}`];
}

function splitSlides(md: string): string[] {
  return md
    .replace(/\r\n/g, "\n")
    .split(/\n---\n/)
    .map((s) => s.trim())
    .filter((s) => s.length > 0);
}

export const courseTitle: string = courseJson.title;
export const board: string = courseJson.board;

export const chapters: Chapter[] = courseJson.chapters.map((ch) => ({
  number: ch.number,
  title: ch.title,
  theme: ch.theme,
  concepts: ch.concepts.map((c) => {
    const slidesMd = lessonFile(c.id, "slides.md");
    const cheatJson = lessonFile(c.id, "cheatsheet.json");
    const taskMd = lessonFile(c.id, "task.md");
    const starter = lessonFile(c.id, "starter.rs");
    const check = lessonFile(c.id, "check.rs");
    const demo = lessonFile(c.id, "demo.rs");
    let cheats: CheatEntry[] = [];
    if (cheatJson) {
      try {
        cheats = JSON.parse(cheatJson);
      } catch (e) {
        console.error(`bad cheatsheet.json in ${c.id}`, e);
      }
    }
    return {
      id: c.id,
      title: c.title,
      chapter: ch.number,
      chapterTitle: ch.title,
      available: !!slidesMd,
      slides: slidesMd ? splitSlides(slidesMd) : [],
      cheats,
      task:
        taskMd && starter && check
          ? { description: taskMd, starter: starter.replace(/\r\n/g, "\n"), check, demo: demo?.replace(/\r\n/g, "\n") }
          : undefined,
    };
  }),
}));

export const allConcepts: Concept[] = chapters.flatMap((c) => c.concepts);

export function findConcept(id: string | undefined): Concept | undefined {
  return allConcepts.find((c) => c.id === id);
}
