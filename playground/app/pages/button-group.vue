<script setup lang="ts">
const align = ref("left")
</script>

<template>
  <k-page title="Button group" description="Related buttons joined into one row.">
    <k-section>
      <d-button-group aria-label="Alignment">
        <d-button
          v-for="option in ['left', 'center', 'right']"
          :key="option"
          class="capitalize"
          :aria-pressed="align === option"
          @click="align = option"
          >{{ option }}</d-button
        >
      </d-button-group>
    </k-section>

    <k-section title="Icons">
      <d-button-group aria-label="Page">
        <d-button aria-label="Previous">
          <template #leading><d-chevron-left /></template>
        </d-button>
        <d-button aria-label="Next">
          <template #leading><d-chevron-right /></template>
        </d-button>
      </d-button-group>
    </k-section>

    <k-section title="Split action">
      <d-button-group aria-label="Invite">
        <d-button variant="solid">Invite</d-button>
        <d-dropdown>
          <d-dropdown-trigger>
            <d-button variant="solid" aria-label="More invite options">
              <template #leading><d-chevron-down /></template>
            </d-button>
          </d-dropdown-trigger>
          <d-dropdown-content align="end">
            <d-dropdown-item>Copy invite link</d-dropdown-item>
            <d-dropdown-item>Invite by email</d-dropdown-item>
          </d-dropdown-content>
        </d-dropdown>
      </d-button-group>
    </k-section>

    <k-section title="Sizes">
      <d-button-group v-for="size in ['md', 'sm'] as const" :key="size" :aria-label="`Size ${size}`">
        <d-button :size="size">Day</d-button>
        <d-button :size="size">Week</d-button>
        <d-button :size="size">Month</d-button>
      </d-button-group>
    </k-section>
  </k-page>
</template>
