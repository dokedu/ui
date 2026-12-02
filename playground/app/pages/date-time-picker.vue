<script setup lang="ts">
import { CalendarDateTime, getLocalTimeZone, today } from "@internationalized/date"

const now = today(getLocalTimeZone())
const at = (hour: number, minute = 0, second = 0) =>
  new CalendarDateTime(now.year, now.month, now.day, hour, minute, second)

const dateTime = shallowRef(at(9, 30))
const sizes = shallowRef(at(9, 30))
const small = shallowRef(at(9, 30))
const twentyFour = shallowRef(at(17, 45))
const seconds = shallowRef(at(9, 30, 15))
const bounded = shallowRef(at(10))
const fieldDateTime = shallowRef(at(14))
const empty = shallowRef<CalendarDateTime>()
</script>

<template>
  <k-page title="Date time picker" description="A date and time field with a calendar.">
    <k-section>
      <div class="w-64">
        <d-date-time-picker v-model="dateTime" />
      </div>
    </k-section>

    <k-section title="Sizes">
      <div class="flex w-64 flex-col gap-3">
        <d-date-time-picker v-model="sizes" />
        <d-date-time-picker v-model="small" size="sm" />
      </div>
    </k-section>

    <k-section title="24-hour">
      <div class="w-64">
        <d-date-time-picker v-model="twentyFour" :hour-cycle="24" />
      </div>
    </k-section>

    <k-section title="Seconds">
      <div class="w-64">
        <d-date-time-picker v-model="seconds" granularity="second" />
      </div>
    </k-section>

    <k-section title="Min and max">
      <div class="w-64">
        <d-date-time-picker v-model="bounded" :min-value="at(0)" :max-value="at(23, 59).add({ weeks: 2 })" />
      </div>
    </k-section>

    <k-section title="Disabled">
      <div class="w-64">
        <d-date-time-picker :model-value="at(9, 30)" disabled />
      </div>
    </k-section>

    <k-section title="In a field">
      <div class="w-64">
        <d-field label="Meeting" description="Sent to the team as an invite">
          <d-date-time-picker v-model="fieldDateTime" />
        </d-field>
      </div>
    </k-section>

    <k-section title="Error">
      <div class="w-64">
        <d-field label="Publish at" error="Pick a time in the future">
          <d-date-time-picker v-model="empty" />
        </d-field>
      </div>
    </k-section>
  </k-page>
</template>
