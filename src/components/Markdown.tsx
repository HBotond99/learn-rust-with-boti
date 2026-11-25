import { useEffect, useState } from "react";
import ReactMarkdown from "react-markdown";
import remarkGfm from "remark-gfm";
import * as monaco from "monaco-editor";
import { renderVisual } from "../visuals";

/** Rust code block, syntax-coloured with Monaco's tokenizer (same colours as the editor). */
function CodeBlock({ code, lang }: { code: string; lang: string }) {
  const [html, setHtml] = useState<string | null>(null);
  useEffect(() => {
    let alive = true;
    monaco.editor.colorize(code, lang === "rs" ? "rust" : lang, { tabSize: 4 }).then((h) => alive && setHtml(h));
    return () => {
      alive = false;
    };
  }, [code, lang]);
  return html ? (
    <pre className="code" dangerouslySetInnerHTML={{ __html: html }} />
  ) : (
    <pre className="code">{code}</pre>
  );
}

/**
 * Markdown with three custom fenced-block languages:
 *   ```visual   {"type": "bits", ...}   -> interactive diagram (see src/visuals)
 *   ```why      markdown                -> highlighted "why this matters on a microcontroller" card
 *   ```hint     markdown                -> collapsible hint (used in tasks)
 *   ```book     markdown                -> link-out card to the matching Rust book section
 */
export default function Markdown({ text }: { text: string }) {
  return (
    <div className="md">
      <ReactMarkdown
        remarkPlugins={[remarkGfm]}
        components={{
          a: ({ href, children }) => (
            <a href={href} target="_blank" rel="noreferrer">
              {children}
            </a>
          ),
          pre: ({ children }) => <>{children}</>,
          code: ({ className, children }) => {
            const lang = /language-(\S+)/.exec(className ?? "")?.[1];
            const body = String(children ?? "").replace(/\n$/, "");
            // indented (unfenced) code blocks have no language: treat multi-line ones as Rust
            if (!lang) return body.includes("\n") ? <CodeBlock code={body} lang="rust" /> : <code className="inline">{children}</code>;
            if (lang === "visual") return renderVisual(body);
            if (lang === "why")
              return (
                <div className="card why">
                  <div className="card-label">⚙ Why it matters on a microcontroller</div>
                  <Markdown text={body} />
                </div>
              );
            if (lang === "eng")
              return (
                <div className="card eng">
                  <div className="card-label">📐 Engineering connection</div>
                  <Markdown text={body} />
                </div>
              );
            if (lang === "hint")
              return (
                <details className="card hint">
                  <summary>💡 Hint</summary>
                  <Markdown text={body} />
                </details>
              );
            if (lang === "book")
              return (
                <div className="card book">
                  <div className="card-label">📖 In the Rust book</div>
                  <Markdown text={body} />
                </div>
              );
            return <CodeBlock code={body} lang={lang} />;
          },
        }}
      >
        {text}
      </ReactMarkdown>
    </div>
  );
}
