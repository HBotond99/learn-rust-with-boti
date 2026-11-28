// Smart autocomplete for the task editor: a small LSP client that connects Monaco to
// rust-analyzer (the engine behind Rust in VS Code). It gives type-aware completion
// (methods of the value before the dot, auto-imports), hover docs, parameter hints and
// live error squiggles. Until rust-analyzer is ready, or when it isn't installed, a
// simple keyword/snippet list fills in.

import * as monaco from "monaco-editor";
import { LspTransport, lspConnect, lspInstall } from "./backend";
// the boti module (charts, sliders) the runner appends to every program, so `boti::` completes here too
import BOTI_PRELUDE from "../src-tauri/src/boti_prelude.rs?raw";

export type LspStatus = "off" | "starting" | "indexing" | "ready" | "missing" | "installing" | "error";

type Json = any; // eslint-disable-line @typescript-eslint/no-explicit-any

const SETTINGS = {
  checkOnSave: false, // no background `cargo check`: errors come from ▶ Run / ✓ Check and native diagnostics
  cargo: { buildScripts: { enable: false } },
  procMacro: { enable: false },
  completion: { autoimport: { enable: true }, callable: { snippets: "fill_arguments" } },
  diagnostics: { enable: true, experimental: { enable: false } },
};

class RustLsp {
  status: LspStatus = "off";
  detail = "";
  private listeners = new Set<() => void>();
  private transport: LspTransport | null = null;
  private nextId = 1;
  private pending = new Map<number, { resolve: (v: Json) => void; reject: (e: unknown) => void }>();
  private uri = "";
  private version = 0;
  private opened = false;
  private model: monaco.editor.ITextModel | null = null;
  private changeSub: monaco.IDisposable | null = null;
  private progress = new Set<string | number>();

  subscribe(fn: () => void) {
    this.listeners.add(fn);
    return () => void this.listeners.delete(fn);
  }
  private set(status: LspStatus, detail = "") {
    this.status = status;
    this.detail = detail;
    this.listeners.forEach((f) => f());
  }
  get active() {
    return this.status === "ready" || this.status === "indexing";
  }

  async start() {
    if (this.status !== "off" && this.status !== "error") return;
    this.set("starting");
    try {
      this.transport = await lspConnect(
        (m) => this.onMessage(m),
        () => this.onExit(),
      );
      const root = this.transport.root.replace(/\\/g, "/");
      const toUri = (p: string) => "file:///" + p.split("/").map(encodeURIComponent).join("/").replace(/^([A-Za-z])%3A/, "$1:");
      this.uri = toUri(root + "/src/lib.rs");
      await this.request("initialize", {
        processId: null,
        rootUri: toUri(root),
        workspaceFolders: [{ uri: toUri(root), name: "task" }],
        initializationOptions: SETTINGS,
        capabilities: {
          experimental: { serverStatusNotification: true },
          window: { workDoneProgress: true },
          workspace: { configuration: true },
          textDocument: {
            synchronization: { didSave: false },
            completion: {
              completionItem: {
                snippetSupport: true,
                documentationFormat: ["markdown", "plaintext"],
                labelDetailsSupport: true,
                insertReplaceSupport: true,
                deprecatedSupport: true,
              },
              contextSupport: true,
            },
            hover: { contentFormat: ["markdown", "plaintext"] },
            signatureHelp: {
              signatureInformation: {
                documentationFormat: ["markdown", "plaintext"],
                parameterInformation: { labelOffsetSupport: true },
                activeParameterSupport: true,
              },
            },
            publishDiagnostics: {},
          },
        },
      });
      this.notify("initialized", {});
      this.set("indexing");
      if (this.model) this.sync();
    } catch (e) {
      const msg = String(e).replace(/^Error: /, "");
      this.transport = null;
      this.set(msg.includes("missing") ? "missing" : "error", msg);
    }
  }

  async install() {
    this.set("installing");
    try {
      await lspInstall();
      this.status = "off";
      await this.start();
    } catch (e) {
      this.set("error", String(e));
    }
  }

  private onExit() {
    this.transport = null;
    this.opened = false;
    this.pending.forEach((p) => p.reject(new Error("rust-analyzer stopped")));
    this.pending.clear();
    if (this.model) monaco.editor.setModelMarkers(this.model, "rust-analyzer", []);
    if (this.active || this.status === "starting") this.set("error", "rust-analyzer stopped");
  }

  // ---- JSON-RPC
  private write(msg: Json) {
    this.transport?.send(JSON.stringify({ jsonrpc: "2.0", ...msg }));
  }
  request(method: string, params: Json): Promise<Json> {
    const id = this.nextId++;
    return new Promise((resolve, reject) => {
      this.pending.set(id, { resolve, reject });
      this.write({ id, method, params });
    });
  }
  notify(method: string, params: Json) {
    this.write({ method, params });
  }

  private onMessage(raw: string) {
    let m: Json;
    try {
      m = JSON.parse(raw);
    } catch {
      return;
    }
    if (m.id !== undefined && m.method === undefined) {
      const p = this.pending.get(m.id);
      if (!p) return;
      this.pending.delete(m.id);
      if (m.error) p.reject(m.error);
      else p.resolve(m.result);
      return;
    }
    if (m.id !== undefined) {
      // a request from the server
      let result: Json = null;
      if (m.method === "workspace/configuration") result = (m.params?.items ?? []).map(() => SETTINGS);
      this.write({ id: m.id, result });
      return;
    }
    if (m.method === "$/progress") {
      const kind = m.params?.value?.kind;
      if (kind === "begin") this.progress.add(m.params.token);
      if (kind === "end") this.progress.delete(m.params.token);
      // serverStatus (below) decides ready/indexing; progress titles just make the chip informative
      if (kind === "begin" && this.status === "indexing") this.set("indexing", m.params.value.title ?? "");
    } else if (m.method === "textDocument/publishDiagnostics") {
      if (!this.model || !sameUri(m.params.uri, this.uri)) return;
      const markers = (m.params.diagnostics ?? [])
        .filter((d: Json) => (d.severity ?? 1) <= 2 && d.range.start.line < this.model!.getLineCount())
        .map((d: Json) => ({
          ...toRange(d.range),
          severity: d.severity === 2 ? monaco.MarkerSeverity.Warning : monaco.MarkerSeverity.Error,
          message: d.message,
          source: "rust-analyzer",
        }));
      monaco.editor.setModelMarkers(this.model, "rust-analyzer", markers);
    } else if (m.method === "experimental/serverStatus") {
      // rust-analyzer says when it has finished loading the workspace
      if (this.active) this.set(m.params?.quiescent ? "ready" : "indexing");
    }
  }

  // ---- document sync: whichever task editor is open is "src/lib.rs"
  attach(model: monaco.editor.ITextModel) {
    this.changeSub?.dispose();
    this.model = model;
    this.changeSub = model.onDidChangeContent(() => this.sync());
    if (this.active) this.sync();
  }
  detach(model: monaco.editor.ITextModel) {
    if (this.model !== model) return;
    this.changeSub?.dispose();
    this.changeSub = null;
    monaco.editor.setModelMarkers(model, "rust-analyzer", []);
    this.model = null;
  }
  private sync() {
    if (!this.model || !this.transport || !this.active) return; // nothing before `initialized`
    const text = this.model.getValue() + "\n" + BOTI_PRELUDE; // appended: positions in the learner's code don't move
    this.version++;
    if (!this.opened) {
      this.opened = true;
      this.notify("textDocument/didOpen", { textDocument: { uri: this.uri, languageId: "rust", version: this.version, text } });
    } else {
      this.notify("textDocument/didChange", { textDocument: { uri: this.uri, version: this.version }, contentChanges: [{ text }] });
    }
  }
  owns(model: monaco.editor.ITextModel) {
    return this.active && this.model === model;
  }
  docPos(pos: monaco.Position) {
    return { textDocument: { uri: this.uri }, position: { line: pos.lineNumber - 1, character: pos.column - 1 } };
  }
}

export const rustLsp = new RustLsp();

const sameUri = (a: string, b: string) => decodeURIComponent(a).toLowerCase() === decodeURIComponent(b).toLowerCase();

const toRange = (r: Json): monaco.IRange => ({
  startLineNumber: r.start.line + 1,
  startColumn: r.start.character + 1,
  endLineNumber: r.end.line + 1,
  endColumn: r.end.character + 1,
});

const md = (d: Json): monaco.IMarkdownString | undefined =>
  d == null ? undefined : typeof d === "string" ? { value: d } : { value: d.value ?? "" };

const K = monaco.languages.CompletionItemKind;
// LSP CompletionItemKind (1-based) -> Monaco
const KIND: Record<number, monaco.languages.CompletionItemKind> = {
  1: K.Text, 2: K.Method, 3: K.Function, 4: K.Constructor, 5: K.Field, 6: K.Variable, 7: K.Class,
  8: K.Interface, 9: K.Module, 10: K.Property, 11: K.Unit, 12: K.Value, 13: K.Enum, 14: K.Keyword,
  15: K.Snippet, 16: K.Color, 17: K.File, 18: K.Reference, 19: K.Folder, 20: K.EnumMember,
  21: K.Constant, 22: K.Struct, 23: K.Event, 24: K.Operator, 25: K.TypeParameter,
};

// ---------------------------------------------------------------- fallback (no rust-analyzer yet)

const S = monaco.languages.CompletionItemInsertTextRule.InsertAsSnippet;
const SNIPPETS: [string, string, string][] = [
  ["fn", "fn ${1:name}(${2}) -> ${3:()} {\n\t$0\n}", "function"],
  ["pub fn", "pub fn ${1:name}(${2}) -> ${3:()} {\n\t$0\n}", "public function"],
  ["main", "fn main() {\n\t$0\n}", "program entry point"],
  ["let", "let ${1:name} = $0;", "binding"],
  ["let mut", "let mut ${1:name} = $0;", "mutable binding"],
  ["if", "if ${1:condition} {\n\t$0\n}", "if"],
  ["if let", "if let Some(${1:x}) = ${2:option} {\n\t$0\n}", "if let"],
  ["match", "match ${1:value} {\n\t${2:pattern} => $0,\n\t_ => {}\n}", "match"],
  ["for", "for ${1:x} in ${2:iter} {\n\t$0\n}", "for loop"],
  ["while", "while ${1:condition} {\n\t$0\n}", "while loop"],
  ["while let", "while let Some(${1:x}) = ${2:iter}.next() {\n\t$0\n}", "while let"],
  ["loop", "loop {\n\t$0\n}", "endless loop"],
  ["struct", "struct ${1:Name} {\n\t${2:field}: ${3:f32},\n}", "struct"],
  ["enum", "enum ${1:Name} {\n\t${2:Variant},\n}", "enum"],
  ["impl", "impl ${1:Type} {\n\t$0\n}", "impl block"],
  ["impl trait", "impl ${1:Trait} for ${2:Type} {\n\t$0\n}", "trait impl"],
  ["trait", "trait ${1:Name} {\n\tfn ${2:method}(&self);\n}", "trait"],
  ["derive", "#[derive(Debug, Clone, Copy, PartialEq)]", "derive attribute"],
  ["test", "#[test]\nfn ${1:it_works}() {\n\t$0\n}", "unit test"],
  ["println!", 'println!("${1:{}}", ${2:value});', "print a line"],
  ["print!", 'print!("${1}");', "print without newline"],
  ["eprintln!", 'eprintln!("${1:{}}", ${2:value});', "print to stderr"],
  ["format!", 'format!("${1:{}}", ${2:value})', "build a String"],
  ["vec!", "vec![$0]", "Vec literal"],
  ["assert_eq!", "assert_eq!(${1:left}, ${2:right});", "assert equal"],
  ["assert!", "assert!(${1:condition});", "assert"],
  ["read_line", "let mut ${1:line} = String::new();\nstd::io::stdin().read_line(&mut ${1:line}).expect(\"read failed\");", "read a line from stdin"],
];
const KEYWORDS = (
  "as break const continue crate else enum extern false fn for if impl in let loop match mod move mut pub ref " +
  "return self Self static struct super trait true type unsafe use where while async await dyn"
).split(" ");
const TYPES = (
  "u8 u16 u32 u64 u128 usize i8 i16 i32 i64 i128 isize f32 f64 bool char str String Vec Option Some None " +
  "Result Ok Err Box Rc RefCell Arc Mutex HashMap HashSet VecDeque BTreeMap"
).split(" ");

let registered = false;

/** Register the Rust completion / hover / signature providers once. */
export function registerRustLanguageFeatures() {
  if (registered) return;
  registered = true;

  monaco.languages.registerCompletionItemProvider("rust", {
    triggerCharacters: [".", ":", "("],
    async provideCompletionItems(model, position, context) {
      const word = model.getWordUntilPosition(position);
      const defRange = new monaco.Range(position.lineNumber, word.startColumn, position.lineNumber, word.endColumn);

      if (rustLsp.owns(model)) {
        try {
          const res = await rustLsp.request("textDocument/completion", {
            ...rustLsp.docPos(position),
            context: { triggerKind: context.triggerKind + 1, triggerCharacter: context.triggerCharacter },
          });
          const items: Json[] = Array.isArray(res) ? res : (res?.items ?? []);
          return {
            incomplete: !Array.isArray(res) && !!res?.isIncomplete,
            suggestions: items.map((it) => {
              const te = it.textEdit;
              let range: monaco.IRange | monaco.languages.CompletionItemRanges = defRange;
              if (te?.range) range = toRange(te.range);
              else if (te?.insert) range = { insert: toRange(te.insert), replace: toRange(te.replace) };
              return {
                label: { label: it.label, detail: it.labelDetails?.detail, description: it.labelDetails?.description },
                kind: KIND[it.kind] ?? K.Text,
                detail: it.detail,
                documentation: md(it.documentation),
                insertText: te?.newText ?? it.insertText ?? it.label,
                insertTextRules: it.insertTextFormat === 2 ? S : undefined,
                range,
                sortText: it.sortText,
                filterText: it.filterText,
                preselect: it.preselect,
                tags: it.deprecated ? [monaco.languages.CompletionItemTag.Deprecated] : undefined,
                additionalTextEdits: it.additionalTextEdits?.map((e: Json) => ({ range: toRange(e.range), text: e.newText })),
              } as monaco.languages.CompletionItem;
            }),
          };
        } catch {
          return { suggestions: [] };
        }
      }

      // fallback: snippets, keywords and common types (word-based suggestions add the file's own names)
      if (context.triggerCharacter) return { suggestions: [] };
      return {
        suggestions: [
          ...SNIPPETS.map(([label, body, doc]) => ({
            label,
            kind: K.Snippet,
            detail: doc,
            insertText: body,
            insertTextRules: S,
            range: defRange,
          })),
          ...KEYWORDS.map((k) => ({ label: k, kind: K.Keyword, insertText: k, range: defRange })),
          ...TYPES.map((t) => ({ label: t, kind: K.Struct, insertText: t, range: defRange })),
        ],
      };
    },
  });

  monaco.languages.registerHoverProvider("rust", {
    async provideHover(model, position) {
      if (!rustLsp.owns(model)) return null;
      try {
        const h = await rustLsp.request("textDocument/hover", rustLsp.docPos(position));
        if (!h?.contents) return null;
        const list = Array.isArray(h.contents) ? h.contents : [h.contents];
        return {
          contents: list.map((c: Json) => (typeof c === "string" ? { value: c } : c.language ? { value: "```" + c.language + "\n" + c.value + "\n```" } : { value: c.value })),
          range: h.range ? toRange(h.range) : undefined,
        };
      } catch {
        return null;
      }
    },
  });

  monaco.languages.registerSignatureHelpProvider("rust", {
    signatureHelpTriggerCharacters: ["(", ","],
    signatureHelpRetriggerCharacters: [","],
    async provideSignatureHelp(model, position) {
      if (!rustLsp.owns(model)) return null;
      try {
        const s = await rustLsp.request("textDocument/signatureHelp", rustLsp.docPos(position));
        if (!s?.signatures?.length) return null;
        return {
          value: {
            activeSignature: s.activeSignature ?? 0,
            activeParameter: s.activeParameter ?? s.signatures[s.activeSignature ?? 0]?.activeParameter ?? 0,
            signatures: s.signatures.map((sig: Json) => ({
              label: sig.label,
              documentation: md(sig.documentation),
              parameters: (sig.parameters ?? []).map((p: Json) => ({ label: p.label, documentation: md(p.documentation) })),
              activeParameter: sig.activeParameter,
            })),
          },
          dispose() {},
        };
      } catch {
        return null;
      }
    },
  });
}
