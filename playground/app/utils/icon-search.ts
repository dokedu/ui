// Ranks an icon against the icons page's search: its exact name first, then an alias, names starting with the search,
// a later word starting with it, anywhere in the name, inside an alias, then an exact search keyword and a keyword
// starting with it. Lower is better; undefined is no match. The search and keywords are hyphenated like names.
export type IconSearchEntry = { name: string; aliases: string[]; keywords: string[] }

export function iconRank(icon: IconSearchEntry, search: string): number | undefined {
  const { name, aliases, keywords } = icon
  if (name === search) return 0
  if (aliases.includes(search)) return 1
  if (name.startsWith(search)) return 2
  if (name.split("-").some((word) => word.startsWith(search))) return 3
  if (name.includes(search)) return 4
  if (aliases.some((alias) => alias.includes(search))) return 5
  if (keywords.includes(search)) return 6
  if (keywords.some((keyword) => keyword.startsWith(search))) return 7
  return undefined
}

// Search text the way names are written: lowercase, words joined by hyphens
export const searchForm = (text: string) => text.trim().toLowerCase().replace(/\s+/g, "-")

// Name order for the icons page: alphabetical, except that steps of one scale sort in their real order (signal-zero,
// -low, -medium, -high; align-left, -center, -right), and numbers by value (columns-2 before columns-10). Each word
// becomes a sort key: a scale's steps all take the place of its first word alphabetically, then their step.
const scales = [
  ["empty", "zero", "none", "minimal", "low", "small", "half", "medium", "high", "large", "full"],
  ["center", "top", "left", "start", "first", "middle", "bottom", "right", "end", "last"],
]
const stepOf: Record<string, number> = {
  zero: 0,
  none: 0,
  empty: 0,
  minimal: 1,
  low: 2,
  small: 2,
  half: 3,
  medium: 3,
  high: 4,
  large: 4,
  full: 5,
  top: 0,
  left: 0,
  start: 0,
  first: 0,
  center: 1,
  middle: 1,
  bottom: 2,
  right: 2,
  end: 2,
  last: 2,
}
function sortKey(word: string): string {
  const scale = scales.find((words) => words.includes(word))
  if (scale) return `${[...scale].sort()[0]}\u0001${stepOf[word]}${word}`
  return /^\d+$/.test(word) ? word.padStart(4, "0") : word
}
export function compareIconNames(a: string, b: string): number {
  const left = a.split("-").map(sortKey)
  const right = b.split("-").map(sortKey)
  for (let index = 0; index < Math.min(left.length, right.length); index++) {
    if (left[index] !== right[index]) return left[index]! < right[index]! ? -1 : 1
  }
  return left.length - right.length
}
