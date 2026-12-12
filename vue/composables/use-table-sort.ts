import { ref, reactive } from "vue"
import type { Ref } from "vue"

import { type TableSortDirection } from "#/utils/table"

// The column a d-table is sorted by and its direction, for d-table-head's `sort`. The app sorts the rows (or asks
// the server to) from `key` and `direction`:
//   const sort = useTableSort<"name" | "joined">({ key: "name", direction: "ascending" })
//   <d-table-head :sort="sort.of('name')" @update:sort="sort.set('name', $event)">Name</d-table-head>
export function useTableSort<K extends string>(initial?: { key: K; direction: TableSortDirection }) {
  const key = ref(initial?.key) as Ref<K | undefined>
  const direction = ref<TableSortDirection>(initial?.direction ?? "ascending")

  return reactive({
    key,
    direction,
    /** The direction to show on a column's head */
    of: (column: K): TableSortDirection | "none" => (key.value === column ? direction.value : "none"),
    set: (column: K, next: TableSortDirection) => {
      key.value = column
      direction.value = next
    },
    clear: () => {
      key.value = undefined
    },
  })
}
