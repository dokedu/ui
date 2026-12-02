<script setup lang="ts">
const defaultKeywords = ref(["design", "planning"])
const keywords = ref(["design", "planning"])
const smallKeywords = ref(["design", "planning"])
const limitedKeywords = ref(["design", "planning"])
const domains = ref(["example.com"])
const empty = ref<string[]>([])
</script>

<template>
  <k-page title="Tags input" description="Free-form values as removable chips.">
    <k-section>
      <div class="w-80">
        <d-tags-input v-model="defaultKeywords" placeholder="Add a keyword" aria-label="Keywords" />
      </div>
    </k-section>

    <k-section title="Sizes">
      <div class="flex w-80 flex-col gap-3">
        <d-tags-input v-model="keywords" placeholder="Add a keyword" aria-label="Keywords" />
        <d-tags-input v-model="smallKeywords" size="sm" placeholder="Add a keyword" aria-label="Keywords" />
      </div>
    </k-section>

    <k-section title="Limit">
      <div class="w-80">
        <d-tags-input v-model="limitedKeywords" :max="3" placeholder="Add a keyword" aria-label="Keywords" />
      </div>
    </k-section>

    <k-section title="In a field">
      <div class="flex w-80 flex-col gap-4">
        <d-field label="Allowed domains" description="People with these email domains can join the workspace">
          <d-tags-input v-model="domains" placeholder="Add a domain" />
        </d-field>
        <d-field label="Allowed domains" error="Add at least one domain">
          <d-tags-input v-model="empty" placeholder="Add a domain" />
        </d-field>
        <d-field label="Disabled">
          <d-tags-input :model-value="['example.com']" disabled />
        </d-field>
      </div>
    </k-section>
  </k-page>
</template>
