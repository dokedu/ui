// Blocks any publish that isn't a plain x.y.z of 2.0.0 or above. Versions 0.0.1 to 1.0.10 belong to an old package
// under the same name (deprecated on npm), so the kit starts at 2.0.0 and follows semver from there: breaking changes
// bump the major. Runs as prepublishOnly and in the publish workflow.
//   node scripts/check-version.ts            checks package.json
//   node scripts/check-version.ts v2.0.0     also checks that the tag matches package.json
import { readFileSync } from "node:fs"

const { version } = JSON.parse(readFileSync(new URL("../package.json", import.meta.url), "utf8")) as { version: string }
const tag = process.argv[2]
const major = /^(\d+)\.\d+\.\d+$/.exec(version)?.[1]

if (major === undefined || Number(major) < 2) {
  console.error(
    `package.json version ${version} is not x.y.z of 2.0.0 or above. 0.x and 1.x are taken by the old package.`,
  )
  process.exit(1)
}
if (tag !== undefined && tag !== `v${version}`) {
  console.error(`Tag ${tag} doesn't match package.json version ${version}.`)
  process.exit(1)
}
console.log(`Version ${version} OK`)
