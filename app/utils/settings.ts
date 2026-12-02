import type { InjectionKey, Ref } from "vue"

// d-settings-section hands its heading id to the d-settings-header inside, so the section is named by its title
export const settingsSectionKey: InjectionKey<string> = Symbol("d-settings-section")

// d-settings-group-header puts its title id here, so the group is named by its header
export const settingsGroupKey: InjectionKey<Ref<string | undefined>> = Symbol("d-settings-group")
