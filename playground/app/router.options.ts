// Scrolls the kitchen's main area instead of the window: to the top on a new page, to the anchor on a hash link, and
// back to where it was on back and forward.
import type { RouterConfig } from "nuxt/schema"
import { START_LOCATION } from "vue-router"

function scrollKitchen(hash: string, restore: boolean, smooth = false) {
  const viewport = kitchenViewport.value
  if (!viewport) return
  const target = hash ? document.getElementById(decodeURIComponent(hash.slice(1))) : null
  const position = historyPosition()
  const saved = restore && position !== undefined ? kitchenScrollPositions.get(position) : undefined
  if (saved !== undefined) viewport.scrollTop = saved
  else if (target)
    target.scrollIntoView({
      block: "start",
      behavior: smooth && !matchMedia("(prefers-reduced-motion: reduce)").matches ? "smooth" : "auto",
    })
  else viewport.scrollTop = 0
}

export default {
  scrollBehavior(to, from, savedPosition) {
    if (from === START_LOCATION) return false
    const restore = savedPosition !== null
    if (to.path === from.path) {
      if (to.hash !== from.hash) scrollKitchen(to.hash, restore, !restore)
      return false
    }
    const nuxtApp = useNuxtApp()
    const router = useRouter()
    return new Promise<false>((resolve) => {
      nuxtApp.hooks.hookOnce("page:loading:end", () => {
        requestAnimationFrame(() => {
          if (router.currentRoute.value.fullPath === to.fullPath) scrollKitchen(to.hash, restore)
          resolve(false)
        })
      })
    })
  },
} satisfies RouterConfig
