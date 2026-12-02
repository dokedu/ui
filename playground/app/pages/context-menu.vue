<template>
  <k-page title="Context menu" description="A menu of actions on right-click or long press.">
    <k-section>
      <d-context-menu>
        <d-context-menu-trigger>
          <div
            class="flex h-32 w-full items-center justify-center rounded-lg border border-dashed border-neutral text-neutral-subtle select-none"
          >
            Right-click here
          </div>
        </d-context-menu-trigger>
        <d-context-menu-content>
          <d-context-menu-label>Team</d-context-menu-label>
          <d-context-menu-item>
            <template #leading><d-icon-settings /></template>
            Rename
          </d-context-menu-item>
          <d-context-menu-item>
            <template #leading><d-icon-link /></template>
            Copy link
            <template #trailing><kbd class="text-xs">⌘L</kbd></template>
          </d-context-menu-item>
          <d-context-menu-item disabled>Archive</d-context-menu-item>
          <d-context-menu-separator />
          <d-context-menu-item tone="danger">
            <template #leading><d-icon-trash /></template>
            Delete
          </d-context-menu-item>
        </d-context-menu-content>
      </d-context-menu>
    </k-section>

    <k-section title="Disabled">
      <d-context-menu>
        <d-context-menu-trigger disabled>
          <div
            class="flex h-20 w-full items-center justify-center rounded-lg border border-dashed border-neutral text-neutral-weak select-none"
          >
            No menu here
          </div>
        </d-context-menu-trigger>
        <d-context-menu-content>
          <d-context-menu-item>Never shown</d-context-menu-item>
        </d-context-menu-content>
      </d-context-menu>
    </k-section>
  </k-page>
</template>
