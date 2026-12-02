<template>
  <k-page title="Hover card" description="A preview that opens while hovering a link.">
    <k-section>
      <p class="text-neutral-subtle">
        Files are shared with the
        <d-hover-card>
          <d-hover-card-trigger>
            <nuxt-link to="/hover-card" class="text-neutral-strong underline underline-offset-4">design team</nuxt-link>
          </d-hover-card-trigger>
          <d-hover-card-content>
            <div class="flex items-start gap-3">
              <span class="flex size-9 shrink-0 items-center justify-center rounded-lg bg-tint text-neutral-subtle">
                <d-icon-users />
              </span>
              <div class="flex min-w-0 flex-col gap-0.5">
                <p class="font-medium text-neutral-strong">Design team</p>
                <p class="text-neutral-subtle">12 members, part of the organization since March.</p>
              </div>
            </div>
          </d-hover-card-content>
        </d-hover-card>
        and everyone in the workspace.
      </p>
    </k-section>

    <k-section title="Placement">
      <d-hover-card>
        <d-hover-card-trigger>
          <nuxt-link to="/hover-card" class="text-neutral-strong underline underline-offset-4">On the right</nuxt-link>
        </d-hover-card-trigger>
        <d-hover-card-content side="right" align="center" class="w-56">
          <p class="text-neutral-subtle">Opens beside the link.</p>
        </d-hover-card-content>
      </d-hover-card>
    </k-section>
  </k-page>
</template>
