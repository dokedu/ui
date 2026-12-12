import { linkKey, sidebarCookieKey } from "#/platform"
import { NuxtLink } from "#components"

export default defineNuxtPlugin(({ vueApp }) => {
  vueApp.provide(linkKey, NuxtLink)
  vueApp.provide(sidebarCookieKey, (name) =>
    useCookie<boolean>(name, { default: () => true, maxAge: 60 * 60 * 24 * 365, sameSite: "lax" }),
  )
})
