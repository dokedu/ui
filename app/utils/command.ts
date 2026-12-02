import type { InjectionKey, Ref } from "vue"

// Shared by d-command's parts. A query matches when every word is in the text or keywords, or its letters appear in
// the text in order ("cbx" finds "Combobox").
export type CommandContext = {
  search: Ref<string>
  listId: string
  matches: Map<symbol, boolean>
  close: () => void
}
export const commandKey: InjectionKey<CommandContext> = Symbol("d-command")

export const commandGroupKey: InjectionKey<Map<symbol, boolean>> = Symbol("d-command-group")

export function commandMatch(query: string, text: string, keywords: string[] = []) {
  const needle = query.trim().toLowerCase()
  if (!needle) return true
  const label = text.toLowerCase()
  const haystack = [label, ...keywords.map((keyword) => keyword.toLowerCase())].join(" ")
  if (needle.split(/\s+/).every((word) => haystack.includes(word))) return true
  let index = 0
  for (const char of label) if (char === needle[index]) index++
  return index === needle.length
}
