<script setup lang="ts">
import { getLocalTimeZone, today } from "@internationalized/date"
import type { DateRange } from "reka-ui"

const now = today(getLocalTimeZone())
const range = shallowRef<DateRange>({ start: now, end: now.add({ days: 6 }) })
const sizes = shallowRef<DateRange>({ start: now, end: now.add({ days: 6 }) })
const small = shallowRef<DateRange>({ start: now, end: now.add({ days: 6 }) })
const empty = shallowRef<DateRange>()
const german = shallowRef<DateRange>({ start: now, end: now.add({ days: 6 }) })
const fieldRange = shallowRef<DateRange>({ start: now, end: now.add({ weeks: 2 }) })
</script>

<template>
  <k-page title="Date range field" description="Types a start and an end date in one field.">
    <k-section>
      <div class="w-72">
        <d-date-range-field v-model="range" />
      </div>
    </k-section>

    <k-section title="Sizes">
      <div class="flex w-72 flex-col gap-3">
        <d-date-range-field v-model="sizes" />
        <d-date-range-field v-model="small" size="sm" />
      </div>
    </k-section>

    <k-section title="Empty">
      <div class="w-72">
        <d-date-range-field v-model="empty" />
      </div>
    </k-section>

    <k-section title="Locale">
      <div class="w-72">
        <d-date-range-field v-model="german" locale="de-DE" />
      </div>
    </k-section>

    <k-section title="In a field">
      <div class="flex w-72 flex-col gap-4">
        <d-field label="Billing period" description="Invoices cover these dates">
          <d-date-range-field v-model="fieldRange" />
        </d-field>
        <d-field label="Leave" error="The team has no one available then">
          <d-date-range-field :model-value="{ start: now, end: now.add({ days: 2 }) }" />
        </d-field>
        <d-field label="Disabled">
          <d-date-range-field :model-value="{ start: now, end: now.add({ days: 2 }) }" disabled />
        </d-field>
      </div>
    </k-section>
  </k-page>
</template>
