import { createGlobalState } from "@vueuse/core"
import { createToastManager } from "reka-ui"
import { ref } from "vue"

// Short notifications from anywhere in the app. They show in <d-toast-viewport>, which the app mounts once in app.vue.
//   const { toast } = useToast()
//   const dismiss = toast({ title: "Invite sent", tone: "success", action: { label: "Undo", onClick: undo } })
//   toast.danger("Couldn't save", { description: "Check your connection." })
export type ToastTone = "neutral" | "success" | "danger" | "warning" | "info"

/** `stack` collapses toasts into a pile that expands on hover; `dedup` lists them and merges repeats */
export type ToastMode = "stack" | "dedup"

export interface ToastData {
  tone: ToastTone
}

export interface ToastOptions {
  title: string
  description?: string
  tone?: ToastTone
  /** A button in the toast; clicking it also closes the toast */
  action?: { label: string; onClick: () => void }
  /** Milliseconds before it closes on its own; 0 keeps it open. Defaults to the viewport's duration. */
  duration?: number
}

type ToneOptions = Omit<ToastOptions, "title" | "tone">
type Dismiss = () => void

// One manager for the whole app. It only relays toasts to the mounted viewport and queues them in the browser until
// it mounts, so nothing leaks between requests on the server. The mode is the viewport's; toast() only reads it.
const useToastState = createGlobalState(() => ({
  manager: createToastManager<ToastData>(),
  mode: ref<ToastMode>("stack"),
}))

export function useToast() {
  const { manager, mode } = useToastState()

  /** Shows a toast and returns a function that closes it */
  function show({ title, description, tone = "neutral", action, duration }: ToastOptions): Dismiss {
    const id = manager.add({
      // reka-ui updates an open toast with the same id instead of adding one, and restarts its timer
      id: mode.value === "dedup" ? `dedup:${tone}:${title}` : undefined,
      title,
      description,
      duration,
      data: { tone },
      actionProps: action && { label: action.label, altText: action.label, onClick: action.onClick },
    })
    return () => manager.close(id)
  }

  const tone =
    (tone: ToastTone) =>
    (title: string, options: ToneOptions = {}) =>
      show({ ...options, title, tone })

  const toast = Object.assign(show, {
    success: tone("success"),
    danger: tone("danger"),
    warning: tone("warning"),
    info: tone("info"),
  })

  /** Closes every toast */
  function dismissAll() {
    manager.close()
  }

  return { toast, dismissAll, manager, mode }
}
