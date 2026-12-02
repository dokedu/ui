<script setup lang="ts">
const rows = Array.from({ length: 24 }, (_, index) => `Row ${index + 1}`)
const view = ref("all")
const selected = ref(0)
</script>

<template>
  <k-page
    title="Content shell"
    description="The page area next to the sidebar: a raised panel with a header, an optional toolbar and footer, and a body that scrolls on its own."
  >
    <k-section frame="sm">
      <d-content-shell title="Members">
        <template #actions><d-button variant="solid">Invite</d-button></template>
        <d-list aria-label="Rows" class="p-1">
          <d-list-items density="compact">
            <d-list-row v-for="row in rows" :key="row"><d-list-text :title="row" /></d-list-row>
          </d-list-items>
        </d-list>
      </d-content-shell>
    </k-section>

    <k-section title="Breadcrumb" frame="sm">
      <d-content-shell>
        <template #title>
          <d-breadcrumb>
            <d-breadcrumb-item to="/content-shell">Teams</d-breadcrumb-item>
            <d-breadcrumb-separator />
            <d-breadcrumb-item current>Design</d-breadcrumb-item>
          </d-breadcrumb>
        </template>
        <template #actions>
          <d-button variant="ghost" aria-label="More">
            <template #leading><d-icon-more-horizontal /></template>
          </d-button>
        </template>
        <div class="p-4 text-neutral-subtle">Team content</div>
      </d-content-shell>
    </k-section>

    <k-section title="Toolbar" frame="sm">
      <d-content-shell title="Inbox">
        <template #toolbar>
          <d-segmented v-model="view" size="sm" aria-label="View">
            <d-segmented-item value="all">All</d-segmented-item>
            <d-segmented-item value="unread">Unread</d-segmented-item>
          </d-segmented>
          <div class="ml-auto w-44">
            <d-input size="sm" placeholder="Search…" aria-label="Search">
              <template #leading><d-icon-search class="size-4" /></template>
            </d-input>
          </div>
        </template>
        <d-list aria-label="Rows" class="p-1">
          <d-list-items density="compact">
            <d-list-row v-for="row in rows" :key="row"><d-list-text :title="row" /></d-list-row>
          </d-list-items>
        </d-list>
      </d-content-shell>
    </k-section>

    <k-section title="Readable width and footer" frame="sm">
      <d-content-shell title="Settings" width="readable" padded>
        <div class="flex flex-col gap-4">
          <d-field label="Workspace name"><d-input model-value="Acme" /></d-field>
          <d-field label="Description"><d-textarea /></d-field>
        </div>
        <template #footer>
          <div class="ml-auto flex items-center gap-2">
            <d-button>Cancel</d-button>
            <d-button variant="solid">Save</d-button>
          </div>
        </template>
      </d-content-shell>
    </k-section>

    <k-section title="Aside" frame="sm">
      <d-content-shell title="Members">
        <d-list aria-label="Rows" class="p-1">
          <d-list-items density="compact">
            <d-list-row v-for="(row, index) in rows" :key="row" :selected="selected === index">
              <d-list-cell grow>
                <template #action><d-list-primary-action :aria-label="row" @click="selected = index" /></template>
                <d-list-text :title="row" />
              </d-list-cell>
            </d-list-row>
          </d-list-items>
        </d-list>
        <template #aside>
          <div class="flex flex-col gap-2 p-5">
            <span class="font-medium text-neutral-strong">{{ rows[selected] }}</span>
            <p v-for="line in 20" :key="line" class="text-neutral-subtle">Detail line {{ line }}</p>
          </div>
        </template>
      </d-content-shell>
    </k-section>

    <k-section title="Fixed header and footer" frame="sm">
      <d-content-shell title="Activity" :scroll="false">
        <d-scroll-area class="min-h-0 flex-1">
          <d-list aria-label="Rows" class="p-1">
            <d-list-items density="compact">
              <d-list-row v-for="row in rows" :key="row"><d-list-text :title="row" /></d-list-row>
            </d-list-items>
          </d-list>
        </d-scroll-area>
        <template #footer
          ><span class="px-2 text-neutral-subtle">{{ rows.length }} rows</span></template
        >
      </d-content-shell>
    </k-section>
  </k-page>
</template>
