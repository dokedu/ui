<script setup lang="ts">
const tones = ["accent", "neutral", "danger", "success", "warning", "info", "purple"] as const

const config = `{
  "name": "workspace",
  "region": "eu-central",
  "replicas": 2
}`

const output = `$ npm run build
> build
> nuxt build

✔ Client built in 4.2s
✔ Server built in 1.8s
✔ You can preview this build with npm run preview, or deploy the .output directory to any host that runs Node.js`
</script>

<template>
  <k-page title="Code" description="Monospace text.">
    <k-section>
      <d-code code="npm install @dokedu/ui" copyable class="w-full max-w-md" />
    </k-section>

    <k-section title="Inline">
      <p class="text-neutral-subtle">
        Run <d-code inline>mise run dev</d-code> to start the kitchen, then open
        <d-code inline code="localhost:3000" />.
      </p>
    </k-section>

    <k-section title="Block">
      <d-code :code="config" class="w-full max-w-md" />
    </k-section>

    <k-section title="Line numbers">
      <d-code :code="config" line-numbers class="w-full max-w-md" />
    </k-section>

    <k-section title="Highlight">
      <div class="flex w-full max-w-md flex-col gap-3">
        <d-code :code="config" line-numbers :highlight="[3]" />
        <d-code :code="output" :highlight="[7]" copyable />
      </div>
    </k-section>

    <k-section title="Highlight tones">
      <div class="flex w-full max-w-md flex-col gap-3">
        <d-code
          v-for="tone in tones"
          :key="tone"
          :code="config"
          line-numbers
          :highlight="[2, 3]"
          :highlight-tone="tone"
        />
      </div>
    </k-section>

    <k-section title="Long lines">
      <div class="flex w-full max-w-md flex-col gap-3">
        <d-code :code="output" copyable />
        <d-code :code="output" copyable wrap />
      </div>
    </k-section>

    <k-section title="Height">
      <d-code :code="`${output}\n${output}`" copyable class="max-h-32 w-full max-w-md" />
    </k-section>
  </k-page>
</template>
