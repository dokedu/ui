import { fileURLToPath } from "node:url"

import tailwindcss from "@tailwindcss/vite"
import { defineNuxtConfig } from "nuxt/config"

// The Dokedu UI layer for Nuxt. Apps install @dokedu/ui from npm and extend this entry:
//   nuxt.config.ts: extends: ["@dokedu/ui/nuxt"]
// Other platforms get their own entry next to it (@dokedu/ui/react, ...), so this import never changes.
export default defineNuxtConfig({
  $meta: { name: "dokedu-ui" },
  // The icons (d-icon-*, d-chevron-*, d-caret-*) come from their own layer, so apps get them through the kit
  extends: ["@dokedu/icons/nuxt"],
  components: [{ path: fileURLToPath(new URL("../vue/components", import.meta.url)) }],
  imports: { dirs: ["composables", "utils"].map((dir) => fileURLToPath(new URL(`../vue/${dir}`, import.meta.url))) },
  modules: [fileURLToPath(new URL("./modules/dokedu-ui", import.meta.url)), "@nuxt/fonts"],
  vite: {
    plugins: [tailwindcss()],
    // The fallback transform can't see color-scheme declarations generated at
    // runtime for nested surfaces. Keep native light-dark() in production.
    css: { lightningcss: { exclude: 1 << 20 /* Features.LightDark */ } },
    optimizeDeps: { include: ["reka-ui"] },
  },
})
