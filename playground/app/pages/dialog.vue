<script setup lang="ts">
const sizes = ["sm", "md", "lg"] as const
const name = ref("Design team")
const open = ref(false)
</script>

<template>
  <k-page title="Dialog" description="A modal window for a focused task.">
    <k-section>
      <d-dialog v-model:open="open">
        <d-dialog-trigger><d-button>Rename team</d-button></d-dialog-trigger>
        <d-dialog-content title="Rename team" description="Everyone on the team sees the new name.">
          <d-field label="Name"><d-input v-model="name" /></d-field>
          <d-dialog-footer>
            <d-dialog-close><d-button>Cancel</d-button></d-dialog-close>
            <d-button variant="solid" @click="open = false">Save</d-button>
          </d-dialog-footer>
        </d-dialog-content>
      </d-dialog>
    </k-section>

    <k-section title="Sizes">
      <d-dialog v-for="size in sizes" :key="size">
        <d-dialog-trigger
          ><d-button>{{ kitchenLabel(size) }}</d-button></d-dialog-trigger
        >
        <d-dialog-content :size="size" :title="kitchenLabel(size)">
          <p class="text-neutral-subtle">The panel grows up to its size and shrinks on small screens.</p>
          <d-dialog-footer>
            <d-dialog-close><d-button variant="solid">Done</d-button></d-dialog-close>
          </d-dialog-footer>
        </d-dialog-content>
      </d-dialog>
    </k-section>

    <k-section title="Long content">
      <d-dialog>
        <d-dialog-trigger><d-button>Terms</d-button></d-dialog-trigger>
        <d-dialog-content title="Workspace terms" description="Read them before you continue.">
          <div class="flex flex-col gap-3 text-neutral-subtle">
            <p v-for="n in 20" :key="n">
              Section {{ n }}. Members of the organization can create teams, invite people and share files inside the
              workspace. Admins decide who can see what.
            </p>
          </div>
          <d-dialog-footer>
            <template #leading><d-button variant="link">Download</d-button></template>
            <d-dialog-close><d-button>Decline</d-button></d-dialog-close>
            <d-dialog-close><d-button variant="solid">Accept</d-button></d-dialog-close>
          </d-dialog-footer>
        </d-dialog-content>
      </d-dialog>
    </k-section>

    <k-section title="Without close button or footer">
      <d-dialog>
        <d-dialog-trigger><d-button>Notice</d-button></d-dialog-trigger>
        <d-dialog-content title="Maintenance tonight" :closable="false">
          <p class="text-neutral-subtle">The workspace is read-only from 22:00 to 23:00. Press Escape to close.</p>
        </d-dialog-content>
      </d-dialog>
    </k-section>

    <k-section title="Nested">
      <d-dialog>
        <d-dialog-trigger><d-button>Members</d-button></d-dialog-trigger>
        <d-dialog-content title="Members" description="People in this workspace.">
          <p class="text-neutral-subtle">Remove someone to see a confirmation on top of this dialog.</p>
          <d-dialog-footer>
            <d-alert-dialog>
              <d-alert-dialog-trigger><d-button tone="danger">Remove Ada</d-button></d-alert-dialog-trigger>
              <d-alert-dialog-content title="Remove Ada?" description="She loses access right away.">
                <d-alert-dialog-footer>
                  <d-alert-dialog-cancel><d-button>Cancel</d-button></d-alert-dialog-cancel>
                  <d-alert-dialog-action
                    ><d-button variant="solid" tone="danger">Remove</d-button></d-alert-dialog-action
                  >
                </d-alert-dialog-footer>
              </d-alert-dialog-content>
            </d-alert-dialog>
          </d-dialog-footer>
        </d-dialog-content>
      </d-dialog>
    </k-section>
  </k-page>
</template>
