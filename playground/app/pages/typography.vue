<script setup lang="ts">
const families = [
  {
    name: "Sans",
    token: "font-sans",
    value: "Inter",
    class: "font-sans",
    description: "Default interface and document text.",
  },
  {
    name: "Mono",
    token: "font-mono",
    value: "JetBrains Mono",
    class: "font-mono",
    description: "Code, tokens, and fixed-width values.",
  },
]

const sizes = [
  { name: "3XL 30", token: "text-3xl", value: "30px / 36px", description: "Page titles." },
  { name: "2XL 24", token: "text-2xl", value: "24px / 32px", description: "Large headings and empty-state titles." },
  { name: "XL 20", token: "text-xl", value: "20px / 28px", description: "Subheadings and prominent introductions." },
  {
    name: "Large 18",
    token: "text-lg",
    value: "18px / 28px",
    description: "Section headings, card and dialog titles.",
  },
  { name: "Base 16", token: "text-base", value: "16px / 24px", description: "Longer reading text." },
  {
    name: "Small 14",
    token: "text-sm",
    value: "14px / 20px",
    description: "Default body text, button labels, inputs, and navigation.",
  },
  { name: "Extra small 12", token: "text-xs", value: "12px / 16px", description: "Captions, badges, and metadata." },
]

const weights = [
  {
    name: "Normal",
    token: "font-normal",
    value: "400",
    description: "Default interface and document text, buttons, labels, and inputs.",
  },
  { name: "Medium", token: "font-medium", value: "500", description: "Headings, titles, and emphasized labels." },
  {
    name: "Semibold",
    token: "font-semibold",
    value: "600",
    description: "Rare emphasis that needs stronger hierarchy.",
  },
]
</script>

<template>
  <k-page title="Typography" description="Font families, sizes and weights.">
    <section class="space-y-3">
      <h2 id="family" class="scroll-mt-10 text-lg font-medium text-neutral-strong select-none">Family</h2>
      <div class="divide-y divide-neutral-subtle">
        <k-token-row v-for="family in families" :key="family.token" v-bind="family">
          <span class="text-base" :class="family.class">{{ family.name }}</span>
        </k-token-row>
      </div>
    </section>

    <section class="space-y-3">
      <h2 id="type-scale" class="scroll-mt-10 text-lg font-medium text-neutral-strong select-none">Type scale</h2>
      <div class="divide-y divide-neutral-subtle">
        <k-token-row v-for="size in sizes" :key="size.token" v-bind="size">
          <span class="truncate" :class="size.token">{{ size.name }}</span>
        </k-token-row>
      </div>
    </section>

    <section class="space-y-3">
      <h2 id="weight" class="scroll-mt-10 text-lg font-medium text-neutral-strong select-none">Weight</h2>
      <div class="divide-y divide-neutral-subtle">
        <k-token-row v-for="weight in weights" :key="weight.token" v-bind="weight">
          <span :class="weight.token">{{ weight.name }}</span>
        </k-token-row>
      </div>
    </section>

    <section class="space-y-3">
      <h2 id="numbers" class="scroll-mt-10 text-lg font-medium text-neutral-strong select-none">Numbers</h2>
      <div class="divide-y divide-neutral-subtle">
        <k-token-row
          token="tabular-nums"
          value="Equal-width digits"
          description="Counts, prices, dates, and anything that changes in place or lines up in columns."
        >
          <span class="tabular-nums">1,284.50</span>
        </k-token-row>
      </div>
    </section>
  </k-page>
</template>
