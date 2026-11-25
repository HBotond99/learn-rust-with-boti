import React from "react";
import ReactDOM from "react-dom/client";
import * as monaco from "monaco-editor";
import editorWorker from "monaco-editor/editor/editor.worker?worker";
import { loader } from "@monaco-editor/react";
import App from "./App";
import "./App.css";

// Bundle Monaco locally instead of loading it from a CDN (the app must work offline).
self.MonacoEnvironment = { getWorker: () => new editorWorker() };
loader.config({ monaco });

// Dark-teal theme, matched to the CSS palette in App.css.
monaco.editor.defineTheme("boti-dark", {
  base: "vs-dark",
  inherit: true,
  rules: [
    { token: "", foreground: "e8f3f1" },
    { token: "keyword", foreground: "ff9d66" },
    { token: "type", foreground: "7ee0d0" },
    { token: "type.identifier", foreground: "7ee0d0" },
    { token: "number", foreground: "d4b8ff" },
    { token: "string", foreground: "b8e68f" },
    { token: "comment", foreground: "8fb3ad", fontStyle: "italic" },
    { token: "attribute", foreground: "ffd27a" },
    { token: "delimiter", foreground: "c9dcd9" },
  ],
  colors: {
    "editor.background": "#0f2a2a",
    "editor.foreground": "#e8f3f1",
    "editor.lineHighlightBackground": "#1d4444",
    "editor.selectionBackground": "#2f6b6b",
    "editorLineNumber.foreground": "#7aa6a0",
    "editorLineNumber.activeForeground": "#cfe6e2",
    "editorCursor.foreground": "#ff9d66",
    "editorWidget.background": "#163a3a",
    "editorHoverWidget.background": "#163a3a",
  },
});
// Set globally *now*: slide/cheat-sheet code blocks are coloured with monaco.editor.colorize,
// which uses the active theme. Without this they used the light "vs" theme (dark text on dark bg).
monaco.editor.setTheme("boti-dark");

ReactDOM.createRoot(document.getElementById("root") as HTMLElement).render(
  <React.StrictMode>
    <App />
  </React.StrictMode>,
);
