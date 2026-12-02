<script setup lang="ts">
import { getLocalTimeZone, isWeekend, today, type DateValue } from "@internationalized/date"
import type { DateRange } from "reka-ui"

const now = today(getLocalTimeZone())
const range = shallowRef<DateRange>({ start: now, end: now.add({ days: 9 }) })
const twoMonths = shallowRef<DateRange>({ start: now, end: now.add({ weeks: 3 }) })
const bounded = shallowRef<DateRange>()
const weekdays = shallowRef<DateRange>()
const isUnavailable = (value: DateValue) => isWeekend(value, "en-US")
</script>

<template>
  <k-page title="Range calendar" description="A month grid to pick a start and an end date from.">
    <k-section>
      <div class="w-fit rounded-xl p-3 material-default">
        <d-range-calendar v-model="range" />
      </div>
    </k-section>

    <k-section title="Two months">
      <div class="w-fit rounded-xl p-3 material-default">
        <d-range-calendar v-model="twoMonths" :number-of-months="2" />
      </div>
    </k-section>

    <k-section title="Min and max">
      <div class="w-fit rounded-xl p-3 material-default">
        <d-range-calendar v-model="bounded" :min-value="now" :max-value="now.add({ months: 1 })" />
      </div>
    </k-section>

    <k-section title="Unavailable dates">
      <div class="w-fit rounded-xl p-3 material-default">
        <d-range-calendar v-model="weekdays" :is-date-unavailable="isUnavailable" />
      </div>
    </k-section>

    <k-section title="Disabled">
      <div class="w-fit rounded-xl p-3 material-default">
        <d-range-calendar :model-value="{ start: now, end: now.add({ days: 4 }) }" disabled />
      </div>
    </k-section>
  </k-page>
</template>
