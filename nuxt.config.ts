import { fileURLToPath } from "node:url"

import tailwindcss from "@tailwindcss/vite"
import { defineNuxtConfig } from "nuxt/config"

// The Dokedu UI layer. Apps extend it through a git dependency:
//   package.json: "@dokedu/ui": "github:dokedu/ui#v0.3.1"
//   nuxt.config.ts: extends: ["@dokedu/ui"]
export default defineNuxtConfig({
  $meta: { name: "dokedu-ui" },
  // The icons (d-icon-*, d-chevron-*, d-caret-*) come from their own layer, so apps get them through the kit
  extends: ["@dokedu/icons/nuxt"],
  modules: [fileURLToPath(new URL("./modules/dokedu-ui", import.meta.url)), "@vueuse/nuxt", "@nuxt/fonts"],
  vite: {
    plugins: [tailwindcss()],
    optimizeDeps: { include: ["reka-ui"] },
  },
})
