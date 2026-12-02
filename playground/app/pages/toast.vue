<script setup lang="ts">
const { toast, dismissAll } = useToast()
const mode = ref("stack")
</script>

<template>
  <k-page title="Toast" description="Short notifications from useToast().">
    <k-section>
      <d-button @click="toast({ title: 'Changes saved' })">Save changes</d-button>
    </k-section>

    <k-section title="Modes">
      <div class="flex w-full flex-col items-center gap-6">
        <d-segmented v-model="mode" aria-label="Mode">
          <d-segmented-item value="stack">Stack</d-segmented-item>
          <d-segmented-item value="dedup">Dedup</d-segmented-item>
        </d-segmented>
        <div class="flex flex-wrap justify-center gap-3">
          <d-button @click="toast({ title: 'Event created' })">Default</d-button>
          <d-button @click="toast.success('Changes saved')">Success</d-button>
          <d-button @click="toast.danger('Couldn’t save changes')">Danger</d-button>
          <d-button @click="toast.info('New version available')">Info</d-button>
          <d-button @click="toast.warning('Storage almost full')">Warning</d-button>
          <d-button @click="toast.success('Invite sent', { description: 'We emailed everyone on the team.' })">
            With description
          </d-button>
          <d-button @click="toast({ title: 'File moved to trash', action: { label: 'Undo', onClick: () => {} } })">
            With action
          </d-button>
          <d-button @click="toast({ title: 'Uploading files', description: 'Stays until closed.', duration: 0 })">
            Stays open
          </d-button>
          <d-button variant="ghost" @click="dismissAll()">Close all</d-button>
        </div>
      </div>
    </k-section>

    <d-toast-viewport :mode="mode === 'dedup' ? 'dedup' : 'stack'" />
  </k-page>
</template>
