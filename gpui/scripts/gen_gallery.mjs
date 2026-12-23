// Snapshot the same category, search, and sort data as playground/app/pages/icons.vue.
// Cargo builds stay independent of Node and the web workspace.
import { readFileSync } from "node:fs"
import { stripTypeScriptTypes } from "node:module"

import { compareIconNames, searchForm } from "../../playground/app/utils/icon-search.ts"

const source = process.argv[2] ?? "../node_modules/@dokedu/icons"
const data = (file) =>
  import("data:text/javascript," + encodeURIComponent(stripTypeScriptTypes(readFileSync(source + "/" + file, "utf8"))))
const { iconManifest } = await data("data/manifest.ts")
const { categories } = await data("src/categories.ts")
const entries = iconManifest
  .toSorted((a, b) => compareIconNames(a.tag, b.tag))
  .map(({ tag, name, category, aliases = [], keywords = [] }, order) => ({
    tag,
    name,
    category,
    aliases,
    keywords: keywords.map(searchForm),
    order,
  }))
  .sort((a, b) => categories.indexOf(a.category) - categories.indexOf(b.category))
console.log("[\n" + entries.map((entry) => "  " + JSON.stringify(entry)).join(",\n") + "\n]")
