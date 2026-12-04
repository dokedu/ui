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
      // Link previews: the kitchen is served at dokedu.com/ui through the website's proxy, and crawlers need
      // absolute image URLs, so these point at the public address (og.png lives in public/)
      meta: [
        { name: "description", content: "The building blocks of good apps." },
        { property: "og:type", content: "website" },
        { property: "og:site_name", content: "Dokedu" },
        { property: "og:title", content: "Dokedu UI" },
        { property: "og:description", content: "The building blocks of good apps." },
        { property: "og:url", content: "https://dokedu.com/ui" },
        { property: "og:image", content: "https://dokedu.com/ui/og.png" },
        { property: "og:image:width", content: "2400" },
        { property: "og:image:height", content: "1260" },
        { property: "og:image:type", content: "image/png" },
        { property: "og:image:alt", content: "Dokedu UI: the building blocks of good apps." },
        { name: "twitter:card", content: "summary_large_image" },
        { name: "twitter:image", content: "https://dokedu.com/ui/og.png" },
      ],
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
