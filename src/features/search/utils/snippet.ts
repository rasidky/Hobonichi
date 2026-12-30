/** FTS5 snippet markers → safe inline highlight spans. */
export function renderSnippet(snippet: string): string {
  const escaped = snippet
    .replace(/&/g, "&amp;")
    .replace(/</g, "&lt;")
    .replace(/>/g, "&gt;");
  return escaped
    .replace(/\u0001/g, '<mark class="bg-brand-terracotta/30 rounded px-0.5">')
    .replace(/\u0002/g, "</mark>");
}