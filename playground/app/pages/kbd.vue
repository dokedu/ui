<template>
  <k-page title="Kbd" description="Keycaps for a keyboard shortcut.">
    <k-section>
      <d-kbd :keys="['mod', 'k']" />
    </k-section>

    <k-section title="Keys">
      <d-kbd :keys="['mod', 'k']" />
      <d-kbd :keys="['shift', 'alt', 'n']" />
      <d-kbd :keys="['ctrl', 'enter']" />
      <d-kbd :keys="['esc']" />
      <d-kbd :keys="['up', 'down']" />
    </k-section>

    <k-section title="Slot">
      <d-kbd>/</d-kbd>
      <d-kbd>?</d-kbd>
    </k-section>

    <k-section title="Sizes">
      <d-kbd :keys="['mod', 's']" />
      <d-kbd size="sm" :keys="['mod', 's']" />
    </k-section>

    <k-section title="In context">
      <d-button>
        Search
        <template #trailing><d-kbd size="sm" :keys="['mod', 'k']" /></template>
      </d-button>
      <p class="text-neutral-subtle">Press <d-kbd>?</d-kbd> to see all shortcuts.</p>
    </k-section>
  </k-page>
</template>
