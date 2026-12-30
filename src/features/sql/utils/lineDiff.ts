export type DiffLine = { kind: "same" | "add" | "remove"; text: string };

/** Simple line diff for SQL version compare (not a merge algorithm). */
export function diffLines(before: string, after: string): DiffLine[] {
  const a = before.replace(/\r\n/g, "\n").split("\n");
  const b = after.replace(/\r\n/g, "\n").split("\n");
  const out: DiffLine[] = [];
  let i = 0;
  let j = 0;
  while (i < a.length || j < b.length) {
    if (i < a.length && j < b.length && a[i] === b[j]) {
      out.push({ kind: "same", text: a[i] });
      i += 1;
      j += 1;
    } else if (j < b.length && (i >= a.length || (i + 1 < a.length && a[i + 1] === b[j]))) {
      out.push({ kind: "add", text: b[j] });
      j += 1;
    } else if (i < a.length) {
      out.push({ kind: "remove", text: a[i] });
      i += 1;
    }
  }
  return out;
}