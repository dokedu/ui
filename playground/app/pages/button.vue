<script setup lang="ts">
const variants = ["solid", "outline", "soft", "ghost", "link"] as const
const tones = ["neutral", "danger", "success", "warning", "info", "purple"] as const
const sizes = ["md", "sm", "inline"] as const
</script>

<template>
  <k-page title="Button" description="Actions and links.">
    <k-section>
      <d-button>Invite people</d-button>
    </k-section>

    <k-section v-for="tone in tones" :key="tone" :title="kitchenLabel(tone)">
      <d-button v-for="variant in variants" :key="variant" :variant="variant" :tone="tone">{{ variant }}</d-button>
    </k-section>

    <k-section title="Sizes">
      <d-button v-for="size in sizes" :key="size" :size="size">{{ kitchenLabel(size) }}</d-button>
    </k-section>

    <k-section title="Icons">
      <d-button variant="solid">
        <template #leading><d-icon-plus /></template>
        New
      </d-button>
      <d-button>
        Options
        <template #trailing><d-chevron-down /></template>
      </d-button>
      <d-button v-for="size in sizes" :key="size" variant="ghost" :size="size" aria-label="Settings">
        <template #leading><d-icon-settings /></template>
      </d-button>
    </k-section>

    <k-section title="Leading and trailing">
      <div class="flex flex-col gap-3">
        <div v-for="size in sizes" :key="size" class="flex items-center gap-2" :data-size="size">
          <d-button :size="size">
            <template #leading><d-icon-plus /></template>
            New
          </d-button>
          <d-button :size="size">
            Options
            <template #trailing><d-chevron-down /></template>
          </d-button>
          <d-button :size="size" variant="ghost">
            <template #leading><d-avatar name="Ada Lovelace" /></template>
            Ada Lovelace
          </d-button>
          <d-button :size="size" variant="ghost">
            <template #leading><d-avatar name="Acme" shape="square" /></template>
            Acme
            <template #trailing><d-chevron-up-down /></template>
          </d-button>
        </div>
      </div>
    </k-section>

    <k-section title="Narrow">
      <div class="flex flex-col gap-3">
        <div v-for="size in sizes" :key="size" class="flex items-center gap-2">
          <d-button
            v-for="narrow in [false, true]"
            :key="`icon-${narrow}`"
            :size="size"
            :narrow="narrow"
            aria-label="More"
          >
            <template #leading><d-chevron-up-down /></template>
          </d-button>
          <d-button v-for="narrow in [false, true]" :key="`text-${narrow}`" :size="size" :narrow="narrow">
            {{ kitchenLabel(size) }}
          </d-button>
        </div>
      </div>
    </k-section>

    <k-section title="Loading">
      <d-button v-for="variant in variants" :key="variant" :variant="variant" loading>Save changes</d-button>
      <d-button loading aria-label="Refresh">
        <template #leading><d-icon-refresh /></template>
      </d-button>
    </k-section>

    <k-section title="States">
      <d-button disabled>Disabled</d-button>
      <d-button variant="solid" disabled>Disabled</d-button>
      <d-button to="/">As a link</d-button>
      <div class="w-64"><d-button spread>Spread to the full width</d-button></div>
      <div class="w-64"><d-button spread="center" variant="solid">Spread and centered</d-button></div>
    </k-section>
  </k-page>
</template>
