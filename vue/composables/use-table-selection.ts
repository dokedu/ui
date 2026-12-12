import { computed, shallowRef, reactive, toValue } from "vue"
import type { MaybeRefOrGetter } from "vue"

// Which rows of a d-table are selected, by key. Selection survives paging and filtering; `all` and `some` look only
// at the rows passed in, for the header checkbox:
//   const selection = useTableSelection(() => rows.value.map((row) => row.id))
//   <d-checkbox :model-value="selection.all" :indeterminate="selection.some" @update:model-value="selection.toggleAll" />
//   <d-checkbox :model-value="selection.has(row.id)" @update:model-value="selection.toggle(row.id, $event)" />
export function useTableSelection<K>(keys: MaybeRefOrGetter<readonly K[]>) {
  const selected = shallowRef(new Set<K>())
  const visible = computed(() => toValue(keys))

  const all = computed(() => visible.value.length > 0 && visible.value.every((key) => selected.value.has(key)))
  const some = computed(() => !all.value && visible.value.some((key) => selected.value.has(key)))

  function update(change: (next: Set<K>) => void) {
    const next = new Set(selected.value)
    change(next)
    selected.value = next
  }

  return reactive({
    /** Selected keys, including rows not shown right now */
    keys: computed(() => [...selected.value]),
    count: computed(() => selected.value.size),
    all,
    some,
    has: (key: K) => selected.value.has(key),
    toggle: (key: K, value = !selected.value.has(key)) => update((next) => (value ? next.add(key) : next.delete(key))),
    /** Selects or clears the rows passed in, leaving others as they are */
    toggleAll: (value = !all.value) =>
      update((next) => visible.value.forEach((key) => (value ? next.add(key) : next.delete(key)))),
    clear: () => update((next) => next.clear()),
  })
}
