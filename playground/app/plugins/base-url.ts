export default defineNuxtPlugin((nuxtApp) => {
  const base = useRuntimeConfig().app.baseURL.replace(/\/+$/, "")
  if (!base) return

  // Keep the asset base's slash, but show the app root as /ui in links and the address bar.
  const cleanRoot = (href: string) => {
    const suffix = href.slice(base.length)
    return href.startsWith(base) && (suffix === "/" || suffix.startsWith("/?") || suffix.startsWith("/#"))
      ? base + suffix.slice(1)
      : href
  }
  const router = useRouter()
  const createHref = router.options.history.createHref.bind(router.options.history)
  router.options.history.createHref = (location) => cleanRoot(createHref(location))

  if (import.meta.client) {
    const syncAddress = () => {
      const { pathname, search, hash } = window.location
      const current = pathname + search + hash
      const clean = cleanRoot(current)
      if (clean !== current) window.history.replaceState(window.history.state, "", clean)
    }
    router.afterEach(syncAddress)
    nuxtApp.hook("app:mounted", syncAddress)
  }
})
