import type { ReactNode } from "react";
import { Text } from "../../../shared/ds";

/** Inline markdown: **bold**, `code`, [text](url) → text. Builds React nodes, never raw HTML. */
function inline(s: string): ReactNode[] {
  const out: ReactNode[] = [];
  const re = /\*\*(.+?)\*\*|`([^`]+)`|\[([^\]]+)\]\([^)]+\)/g;
  let last = 0;
  for (const m of s.matchAll(re)) {
    const i = m.index ?? 0;
    if (i > last) out.push(s.slice(last, i));
    if (m[1] !== undefined) out.push(<strong key={i}>{m[1]}</strong>);
    else if (m[2] !== undefined) out.push(<code key={i}>{m[2]}</code>);
    else out.push(m[3]);
    last = i + m[0].length;
  }
  if (last < s.length) out.push(s.slice(last));
  return out;
}

/** Release notes: headings, bullet lists and paragraphs. */
export function Markdown({ text }: { text: string }) {
  const blocks: ReactNode[] = [];
  let list: string[] = [];
  const flush = () => {
    if (list.length === 0) return;
    const items = list;
    blocks.push(
      <ul key={`l${blocks.length}`} className="md__list">
        {items.map((it, i) => (
          // biome-ignore lint/suspicious/noArrayIndexKey: static text
          <li key={i}>{inline(it)}</li>
        ))}
      </ul>,
    );
    list = [];
  };
  for (const raw of text.split(/\r?\n/)) {
    const line = raw.trim();
    const bullet = line.match(/^[-*]\s+(.*)$/);
    if (bullet) {
      list.push(bullet[1]);
      continue;
    }
    flush();
    if (!line) continue;
    const heading = line.match(/^#{1,6}\s+(.*)$/);
    blocks.push(
      <p key={`p${blocks.length}`} className={heading ? "md__h" : "md__p"}>
        {inline(heading ? heading[1] : line)}
      </p>,
    );
  }
  flush();
  return (
    <Text size="xs" tone={2} className="md">
      {blocks}
    </Text>
  );
}
