// Optional fixture update only. Pass a Vue checkout containing the theme generator.
import { createRequire } from "node:module"
import { resolve } from "node:path"
import { pathToFileURL } from "node:url"
const root = resolve(process.argv[2] ?? "..")
const { chromium } = createRequire(resolve(root, "package.json"))("playwright")
const { themePresets, themeLayers } = await import(pathToFileURL(resolve(root,"vue/utils/theme-colors.ts")))
const inputs = [...themePresets.light,...themePresets.dark,
  ...[0,42,100].flatMap(contrast=>["#808589","#dbd1f2","#190c3b","#ffffff","#000000","#ff0066","#00ff00"].map(background=>({background,contrast,accent:"#ffd060"})))]
const browser = await chromium.launch({executablePath:process.env.CHROME_PATH})
try {
 const page=await browser.newPage()
 const data = await page.evaluate(rows=>{
  const sample=document.createElement("span")
  document.body.appendChild(sample)
  function rgba(value){
    const css=`color(from ${value} srgb r g b)`
    if(!CSS.supports("color",css)) throw new Error(value)
    sample.style.color=css
    const color=getComputedStyle(sample).color
    const [r,g,b,a=1]=color.slice(11,-1).split(/(?: \/ | )/).map(Number)
    if (![r,g,b,a].every(Number.isFinite)) throw new Error(color)
    return [r,g,b,a].map(c=>Math.round(Math.max(0,Math.min(1,c))*255).toString(16).padStart(2,"0")).join("")
  }
  const keys=Object.keys(rows[0].palette).filter(k=>k!=="color-scheme").sort()
  return [keys.join(" "),...rows.map(({theme,layer,palette})=>[
    theme.background.slice(1),theme.accent.slice(1),theme.contrast,layer,palette["color-scheme"],...keys.map(k=>rgba(palette[k]))
  ].join(" "))]
 },inputs.flatMap(theme=>themeLayers(theme).map((palette,layer)=>({theme,layer,palette}))))
 console.log(data.join("\n"))
} finally {await browser.close()}