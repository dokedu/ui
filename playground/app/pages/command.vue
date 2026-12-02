<script setup lang="ts">
const { toast } = useToast()
const open = ref(false)
const shortcutOpen = ref(false)
const linksOpen = ref(false)
const emptyOpen = ref(false)
</script>

<template>
  <k-page
    title="Command"
    description="A command palette: search a list of actions and links, then pick one with the keyboard or a click."
  >
    <k-section>
      <d-command v-model:open="open">
        <template #trigger><d-button>Open palette</d-button></template>
        <d-command-input placeholder="Type a command…" />
        <d-command-list>
          <d-command-group heading="Workspace">
            <d-command-item :keywords="['add', 'create']" @select="toast({ title: 'Workspace created' })">
              <template #leading><d-icon-plus /></template>
              New workspace
            </d-command-item>
            <d-command-item :keywords="['edit']" @select="toast({ title: 'Renaming workspace' })">
              <template #leading><d-icon-pencil /></template>
              Rename workspace
            </d-command-item>
            <d-command-item @select="toast({ title: 'Link copied' })">
              <template #leading><d-icon-link /></template>
              Copy workspace link
            </d-command-item>
          </d-command-group>
          <d-command-group heading="Team">
            <d-command-item :keywords="['add', 'member']" @select="toast({ title: 'Invite sent' })">
              <template #leading><d-icon-user-plus /></template>
              Invite people
              <template #trailing><d-kbd :keys="['mod', 'i']" size="sm" /></template>
            </d-command-item>
            <d-command-item :keywords="['members']" @select="toast({ title: 'Opening team' })">
              <template #leading><d-icon-users /></template>
              Show team
            </d-command-item>
          </d-command-group>
          <d-command-separator />
          <d-command-group heading="Settings">
            <d-command-item :keywords="['preferences']" @select="toast({ title: 'Opening settings' })">
              <template #leading><d-icon-settings /></template>
              Organization settings
            </d-command-item>
            <d-command-item :keywords="['billing', 'plan']" @select="toast({ title: 'Opening billing' })">
              <template #leading><d-icon-credit-card /></template>
              Billing
            </d-command-item>
            <d-command-item disabled>
              <template #leading><d-icon-lock /></template>
              Security
            </d-command-item>
            <d-command-item tone="danger" :keywords="['remove']" @select="toast({ title: 'Workspace deleted' })">
              <template #leading><d-icon-trash /></template>
              Delete workspace
            </d-command-item>
          </d-command-group>
        </d-command-list>
        <d-command-empty />
      </d-command>
    </k-section>

    <k-section title="With shortcut">
      <d-command v-model:open="shortcutOpen" shortcut="shift+mod+p">
        <template #trigger>
          <d-button>
            Actions
            <template #trailing><d-kbd :keys="['shift', 'mod', 'p']" size="sm" /></template>
          </d-button>
        </template>
        <d-command-input />
        <d-command-list>
          <d-command-group heading="Notifications">
            <d-command-item @select="toast({ title: 'Notifications muted' })">
              <template #leading><d-icon-bell /></template>
              Mute notifications
            </d-command-item>
            <d-command-item @select="toast({ title: 'Reminder set' })">
              <template #leading><d-icon-clock /></template>
              Remind me later
            </d-command-item>
          </d-command-group>
        </d-command-list>
        <d-command-empty />
      </d-command>
    </k-section>

    <k-section title="Links">
      <d-command v-model:open="linksOpen">
        <template #trigger><d-button>Go to…</d-button></template>
        <d-command-input placeholder="Jump to a section…" />
        <d-command-list>
          <d-command-group heading="Sections">
            <d-command-item :to="{ hash: '#default' }">
              <template #leading><d-icon-arrow-right /></template>
              Default
            </d-command-item>
            <d-command-item :to="{ hash: '#with-shortcut' }">
              <template #leading><d-icon-arrow-right /></template>
              With shortcut
            </d-command-item>
            <d-command-item :to="{ hash: '#empty' }">
              <template #leading><d-icon-arrow-right /></template>
              Empty
            </d-command-item>
          </d-command-group>
        </d-command-list>
        <d-command-empty />
      </d-command>
    </k-section>

    <k-section title="Empty">
      <d-command v-model:open="emptyOpen">
        <template #trigger><d-button>Search files</d-button></template>
        <d-command-input placeholder="Search files…" />
        <d-command-list />
        <d-command-empty>No files in this workspace yet.</d-command-empty>
      </d-command>
    </k-section>
    <d-toast-viewport />
  </k-page>
</template>
