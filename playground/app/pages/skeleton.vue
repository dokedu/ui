<template>
  <k-page title="Skeleton" description="Placeholder shapes while content loads.">
    <k-section>
      <d-skeleton class="h-16 w-48" />
    </k-section>

    <k-section title="Shapes">
      <d-skeleton class="h-16 w-24" />
      <d-skeleton shape="text" class="w-40" />
      <d-skeleton shape="circle" class="size-8" />
    </k-section>

    <k-section title="A list">
      <div class="flex w-full flex-col gap-4" aria-busy="true">
        <div v-for="i in 3" :key="i" class="flex items-center gap-3">
          <d-skeleton shape="circle" class="size-8" />
          <div class="flex flex-1 flex-col gap-2">
            <d-skeleton shape="text" class="w-1/3" />
            <d-skeleton shape="text" class="w-2/3" />
          </div>
        </div>
      </div>
    </k-section>
  </k-page>
</template>
