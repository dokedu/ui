<script setup lang="ts">
const shadows = [
  { token: "shadow-sm", value: "2 layers", description: "Default: controls, cards and panels resting on the page." },
  { token: "shadow-lg", value: "3 layers", description: "Menus, popovers, tooltips and toasts." },
  { token: "shadow-xl", value: "3 layers", description: "Dialogs and drawers." },
]

const materials = [
  { token: "material-border", value: "Edge only", description: "A surface set apart by its edge alone, no lift." },
  { token: "material-default", value: "Edge · shadow-sm", description: "Buttons, inputs, cards and panels." },
  { token: "material-lg", value: "Edge · shadow-lg", description: "Menus, popovers, tooltips and toasts." },
  { token: "material-xl", value: "Edge · shadow-xl", description: "Dialogs and drawers." },
]

const edges = [
  { token: "--material-edge", value: "1px ring", description: "The hairline edge. Inputs strengthen it on hover." },
  { token: "--material-halo-color", value: "Ring color", description: "An outer halo for focus and invalid states." },
  { token: "--material-halo-width", value: "Default 0px", description: "How far the halo reaches past the edge." },
]
</script>

<template>
  <k-page title="Shadows" description="Elevations and the materials built on them.">
    <section class="space-y-3">
      <h2 id="scale" class="scroll-mt-10 text-lg font-medium text-neutral-strong select-none">Scale</h2>
      <div class="divide-y divide-neutral-subtle">
        <k-token-row v-for="shadow in shadows" :key="shadow.token" v-bind="shadow">
          <div class="my-2 h-10 w-20 rounded-lg bg-layer-2" :class="shadow.token" />
        </k-token-row>
      </div>
    </section>

    <section class="space-y-3">
      <h2 id="materials" class="scroll-mt-10 text-lg font-medium text-neutral-strong select-none">Materials</h2>
      <div class="divide-y divide-neutral-subtle">
        <k-token-row v-for="material in materials" :key="material.token" v-bind="material">
          <div class="my-2 h-10 w-20 rounded-lg" :class="material.token" />
        </k-token-row>
      </div>
    </section>

    <section class="space-y-3">
      <h2 id="overlap" class="scroll-mt-10 text-lg font-medium text-neutral-strong select-none">Overlap</h2>
      <!-- A menu hanging over a card's edge: both edges have to stay clean where they cross -->
      <div class="flex justify-center rounded-xl bg-layer-1 px-6 py-16">
        <div class="relative h-40 w-80 rounded-xl p-4 material-default">
          <p class="font-medium text-neutral-strong">Members</p>
          <p class="text-neutral-subtle">12 people in this workspace.</p>
          <div class="absolute top-16 -right-24 w-48 rounded-xl p-1 text-sm material-lg" role="presentation">
            <d-menu-item>
              <template #leading><d-icon-user /></template>
              Profile
            </d-menu-item>
            <d-menu-item>
              <template #leading><d-icon-settings /></template>
              Settings
            </d-menu-item>
            <d-menu-item tone="danger">
              <template #leading><d-icon-logout /></template>
              Log out
            </d-menu-item>
          </div>
        </div>
      </div>
    </section>

    <section class="space-y-3">
      <h2 id="edges" class="scroll-mt-10 text-lg font-medium text-neutral-strong select-none">Edges and focus</h2>
      <div class="divide-y divide-neutral-subtle">
        <k-token-row v-bind="edges[0]!">
          <div class="flex gap-3">
            <span class="h-8 w-16 rounded-lg material-default" />
            <span class="h-8 w-16 rounded-lg material-default [--material-edge:var(--shadow-ring-strong-color)]" />
            <span class="h-8 w-16 rounded-lg material-default [--material-edge:var(--ring-color-focus)]" />
          </div>
        </k-token-row>
        <k-token-row v-bind="edges[1]!">
          <div class="flex gap-3">
            <span
              class="h-8 w-16 rounded-lg material-default [--material-edge:var(--ring-color-focus)] [--material-halo-color:var(--ring-color-focus-subtle)] [--material-halo-width:2px]"
            />
            <span
              class="h-8 w-16 rounded-lg material-default [--material-edge:var(--ring-color-danger)] [--material-halo-color:var(--ring-color-danger-subtle)] [--material-halo-width:2px]"
            />
          </div>
        </k-token-row>
        <k-token-row v-bind="edges[2]!">
          <div class="flex gap-3">
            <span
              class="h-8 w-16 rounded-lg material-default [--material-edge:var(--ring-color-focus)] [--material-halo-color:var(--ring-color-focus-subtle)]"
            />
            <span
              class="h-8 w-16 rounded-lg material-default [--material-edge:var(--ring-color-focus)] [--material-halo-color:var(--ring-color-focus-subtle)] [--material-halo-width:2px]"
            />
            <span
              class="h-8 w-16 rounded-lg material-default [--material-edge:var(--ring-color-focus)] [--material-halo-color:var(--ring-color-focus-subtle)] [--material-halo-width:4px]"
            />
          </div>
        </k-token-row>
      </div>
    </section>
  </k-page>
</template>
