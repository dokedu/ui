// Rules oxlint can't check: lowercase file names, icons only from @dokedu/icons, no raw colors outside the tokens
import { readdirSync, readFileSync, statSync } from "node:fs"
import { join, relative } from "node:path"

const root = new URL("..", import.meta.url).pathname
const skip = new Set(["node_modules", ".nuxt", ".output", ".git", ".data"])
const allowedNames = new Set(["AGENTS.md", "README.md", "CHANGELOG.md", "LICENSE", "Dockerfile"])
// Colors live in these files only; components use the semantic utilities
const tokenFiles = new Set(["vue/utils/theme-colors.ts"])
const rawColor = /#[0-9a-f]{3,8}\b|\b(?:rgba?|hsla?|oklch|oklab|lab|lch|color)\(/i
const radixVariable = /--radix-/i

const problems: string[] = []

function walk(dir: string) {
  for (const name of readdirSync(dir)) {
    if (skip.has(name)) continue
    const path = join(dir, name)
    const file = relative(root, path)
    if (name !== name.toLowerCase() && !allowedNames.has(name)) problems.push(`${file}: file names are lowercase`)
    if (statSync(path).isDirectory()) {
      walk(path)
      continue
    }
    // Icons come from @dokedu/icons (its d-icon-*, d-chevron-*, d-caret-*); the kit draws none of its own
    if (/^vue\/components\/d-(icon|chevron|caret)\//.test(file)) {
      problems.push(`${file}: icons live in @dokedu/icons, add or change them there`)
    }
    if (!/\.(vue|ts|css)$/.test(name) || tokenFiles.has(file) || file.startsWith("scripts/")) continue
    readFileSync(path, "utf8")
      .split("\n")
      .forEach((line, index) => {
        // Icon markup and URL fragments aren't colors
        const code = line.replace(/href="#[^"]*"|url\(#[^)]*\)/g, "")
        if (rawColor.test(code) || radixVariable.test(code)) {
          problems.push(`${file}:${index + 1}: raw color, use a semantic theme token`)
        }
      })
  }
}

walk(root)
for (const problem of problems) console.error(problem)
process.exit(problems.length ? 1 : 0)
