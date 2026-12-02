<script setup lang="ts">
import { getLocalTimeZone, isWeekend, today, type DateValue } from "@internationalized/date"
import type { DateRange } from "reka-ui"

const now = today(getLocalTimeZone())
const week = () => ({ start: now, end: now.add({ days: 6 }) })
const range = shallowRef<DateRange>(week())
const sizes = shallowRef<DateRange>(week())
const small = shallowRef<DateRange>(week())
const empty = shallowRef<DateRange>()
const twoMonths = shallowRef<DateRange>({ start: now, end: now.add({ weeks: 3 }) })
const bounded = shallowRef<DateRange>()
const weekdays = shallowRef<DateRange>()
const fieldRange = shallowRef<DateRange>(week())
const isUnavailable = (value: DateValue) => isWeekend(value, "en-US")
</script>

<template>
  <k-page title="Date range picker" description="A date range field with a calendar.">
    <k-section>
      <div class="w-72">
        <d-date-range-picker v-model="range" />
      </div>
    </k-section>

    <k-section title="Sizes">
      <div class="flex w-72 flex-col gap-3">
        <d-date-range-picker v-model="sizes" />
        <d-date-range-picker v-model="small" size="sm" />
      </div>
    </k-section>

    <k-section title="Empty">
      <div class="w-72">
        <d-date-range-picker v-model="empty" />
      </div>
    </k-section>

    <k-section title="Two months">
      <div class="w-72">
        <d-date-range-picker v-model="twoMonths" :number-of-months="2" />
      </div>
    </k-section>

    <k-section title="Min and max">
      <div class="w-72">
        <d-date-range-picker v-model="bounded" :min-value="now" :max-value="now.add({ months: 1 })" />
      </div>
    </k-section>

    <k-section title="Unavailable dates">
      <div class="w-72">
        <d-date-range-picker v-model="weekdays" :is-date-unavailable="isUnavailable" />
      </div>
    </k-section>

    <k-section title="In a field">
      <div class="flex w-72 flex-col gap-4">
        <d-field label="Billing period" description="Invoices cover these dates">
          <d-date-range-picker v-model="fieldRange" />
        </d-field>
        <d-field label="Leave" error="The team has no one available then">
          <d-date-range-picker :model-value="week()" />
        </d-field>
        <d-field label="Disabled">
          <d-date-range-picker :model-value="week()" disabled />
        </d-field>
      </div>
    </k-section>
  </k-page>
</template>
