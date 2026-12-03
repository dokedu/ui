// The kitchen: one page per component, in light and dark
export default defineNuxtConfig({
  extends: ["../nuxt"],
  compatibilityDate: "2026-11-01",
  devtools: { enabled: false },
  // Its own build folder, so `mise run typecheck` (nuxt prepare) never rewrites files under a running dev server
  $development: { buildDir: ".nuxt-dev" },
  ignore: [".nuxt/**", ".nuxt-dev/**"],
  app: {
    head: {
      title: "Dokedu UI",
      // The Dokedu mark; the SVG switches to white in a dark browser theme
      link: [
        {
          rel: "icon",
          type: "image/svg+xml",
          href: `${process.env.NUXT_APP_BASE_URL || "/"}favicon.svg`,
        },
      ],
    },
  },
  typescript: {
    appTsConfig: {
      // @ts-expect-error TypeScript 7.1 content mappers are not in Nuxt's tsconfig types yet
      contentMappers: [
        {
          package: "@vue/content-mapper",
          extensions: [".vue"],
          options: {
            target: 3.5,
            languageFeatures: false,
            fallthroughAttributes: true,
          },
        },
      ],
    },
  },
})
