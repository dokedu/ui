import type { Component, InjectionKey, Ref } from "vue"

export const linkKey: InjectionKey<Component> = Symbol("dokedu-link")
export const sidebarCookieKey: InjectionKey<(name: string) => Ref<boolean>> = Symbol("dokedu-sidebar-cookie")
