<script setup lang="ts">
const sides = ["top", "right", "bottom", "left"] as const
const disabled = ref(true)
const shared = shallowRef<HTMLElement>()
const sharedOpen = ref(false)
const members = ["Workspace", "Team", "Organization"]
const formatting = [
  { label: "Bold", icon: resolveComponent("d-icon-bold") },
  { label: "Italic", icon: resolveComponent("d-icon-italic") },
  { label: "Underline", icon: resolveComponent("d-icon-underline") },
  { label: "Strikethrough", icon: resolveComponent("d-icon-strikethrough") },
]
function follow(event: PointerEvent) {
  const target = (event.target as HTMLElement).closest("button")
  if (!target) return
  shared.value = target
  sharedOpen.value = true
}
</script>

<template>
  <k-page title="Tooltip" description="A short label on hover or keyboard focus.">
    <k-section>
      <d-tooltip content="Invite people to the workspace">
        <d-button>Invite</d-button>
      </d-tooltip>
    </k-section>

    <k-section title="Icon buttons">
      <d-tooltip content="Settings">
        <d-button variant="ghost" aria-label="Settings">
          <template #leading><d-icon-settings /></template>
        </d-button>
      </d-tooltip>
      <d-tooltip content="Invite people">
        <d-button variant="ghost" aria-label="Invite people">
          <template #leading><d-icon-users /></template>
        </d-button>
      </d-tooltip>
      <d-tooltip content="Delete">
        <d-button variant="ghost" tone="danger" aria-label="Delete">
          <template #leading><d-icon-trash /></template>
        </d-button>
      </d-tooltip>
    </k-section>

    <k-section title="Group">
      <d-tooltip-group>
        <d-tooltip v-for="action in formatting" :key="action.label" :content="action.label">
          <d-button variant="ghost" :aria-label="action.label">
            <template #leading><component :is="action.icon" /></template>
          </d-button>
        </d-tooltip>
      </d-tooltip-group>
    </k-section>

    <k-section title="Sides">
      <d-tooltip v-for="side in sides" :key="side" :content="`On the ${side}`" :side="side">
        <d-button>{{ side }}</d-button>
      </d-tooltip>
    </k-section>

    <k-section title="Content slot">
      <d-tooltip>
        <d-button>Shortcut</d-button>
        <template #content>Search <kbd class="ml-1 text-neutral-subtle">⌘K</kbd></template>
      </d-tooltip>
      <d-tooltip
        content="Long labels wrap at a readable width instead of running across the screen, like this one does."
      >
        <d-button>Long label</d-button>
      </d-tooltip>
    </k-section>

    <k-section title="One tooltip for many targets">
      <div class="flex gap-2" @pointerover="follow" @pointerleave="sharedOpen = false">
        <d-button v-for="member in members" :key="member">{{ member }}</d-button>
      </div>
      <d-tooltip v-if="shared" v-model:open="sharedOpen" :reference="shared" :content="shared.textContent ?? ''" />
    </k-section>

    <k-section title="Disabled">
      <d-tooltip content="You won't see this while disabled" :disabled="disabled">
        <d-button @click="disabled = !disabled">{{ disabled ? "Tooltip off" : "Tooltip on" }}</d-button>
      </d-tooltip>
    </k-section>
  </k-page>
</template>
