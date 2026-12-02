// Fails unless the npm tarball holds exactly the git-tracked files under package.json "files", plus package.json,
// README.md and LICENSE. Nothing untracked, ignored or hidden (.env, .npmrc, .nuxt, build leftovers) can end up on npm.
//   node scripts/check-pack.ts
import { execFileSync } from "node:child_process"
import { readFileSync } from "node:fs"

const root = new URL("..", import.meta.url)
const { files } = JSON.parse(readFileSync(new URL("package.json", root), "utf8")) as { files: string[] }
const run = (cmd: string, args: string[]) => execFileSync(cmd, args, { cwd: root, encoding: "utf8" })

const [pack] = JSON.parse(run("npm", ["pack", "--dry-run", "--json", "--ignore-scripts"])) as [
  { files: { path: string }[] },
]
const packed = new Set(pack.files.map((file) => file.path))
const expected = new Set([
  "package.json",
  "README.md",
  "LICENSE",
  ...run("git", ["ls-files", "-z", "--", ...files])
    .split("\0")
    .filter(Boolean),
])

const extra = [...packed].filter((path) => !expected.has(path))
const missing = [...expected].filter((path) => !packed.has(path))
const hidden = [...packed].filter((path) => path.split("/").some((part) => part.startsWith(".")))

if (extra.length || missing.length || hidden.length) {
  if (extra.length) console.error(`Not tracked by git, but in the tarball:\n  ${extra.join("\n  ")}`)
  if (missing.length) console.error(`Tracked by git, but not in the tarball:\n  ${missing.join("\n  ")}`)
  if (hidden.length) console.error(`Hidden files in the tarball:\n  ${hidden.join("\n  ")}`)
  process.exit(1)
}
console.log(`Tarball OK: ${packed.size} files, all tracked by git`)
