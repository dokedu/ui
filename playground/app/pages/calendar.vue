<script setup lang="ts">
import { CalendarDate, getLocalTimeZone, isWeekend, today, type DateValue } from "@internationalized/date"

const now = today(getLocalTimeZone())
const date = shallowRef(now)
const twoMonths = shallowRef(now)
const bounded = shallowRef(now)
const weekday = shallowRef<CalendarDate>()
const monday = shallowRef(now)
const german = shallowRef(now)
const isUnavailable = (value: DateValue) => isWeekend(value, "en-US")
</script>

<template>
  <k-page title="Calendar" description="A month grid to pick one date from.">
    <k-section>
      <div class="w-fit rounded-xl p-3 material-default">
        <d-calendar v-model="date" />
      </div>
    </k-section>

    <k-section title="Two months">
      <div class="w-fit rounded-xl p-3 material-default">
        <d-calendar v-model="twoMonths" :number-of-months="2" />
      </div>
    </k-section>

    <k-section title="Min and max">
      <div class="w-fit rounded-xl p-3 material-default">
        <d-calendar v-model="bounded" :min-value="now" :max-value="now.add({ weeks: 2 })" />
      </div>
    </k-section>

    <k-section title="Unavailable dates">
      <div class="w-fit rounded-xl p-3 material-default">
        <d-calendar v-model="weekday" :is-date-unavailable="isUnavailable" />
      </div>
    </k-section>

    <k-section title="Week start and locale">
      <div class="flex flex-wrap gap-4">
        <div class="w-fit rounded-xl p-3 material-default">
          <d-calendar v-model="monday" :week-starts-on="1" />
        </div>
        <div class="w-fit rounded-xl p-3 material-default">
          <d-calendar v-model="german" locale="de-DE" :week-starts-on="1" />
        </div>
      </div>
    </k-section>

    <k-section title="Disabled">
      <div class="w-fit rounded-xl p-3 material-default">
        <d-calendar :model-value="now" disabled />
      </div>
    </k-section>
  </k-page>
</template>
