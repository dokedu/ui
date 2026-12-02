import type { InjectionKey } from "vue"

// Set by d-table-header, -body and -footer, so a row, head or cell picks its look from the part it's in
export type TableSection = "header" | "body" | "footer"
export const tableSectionKey: InjectionKey<TableSection> = Symbol("d-table-section")

export type TableAlign = "left" | "center" | "right"
export type TableSortDirection = "ascending" | "descending"

// Every head and cell: padding, alignment, the separator, the sticky first column and its edge once something
// scrolls under it.
// The separator is a 1px background line, so it can stop where the content does: the first and last cell draw theirs
// from and to their padding. The row sets its color (--table-separator). A second layer paints the row fill on a
// sticky first cell, whose surface covers the fill d-table-row draws underneath.
export const tableCellBase = [
  "px-3 align-middle first:pl-4 last:pr-4 group-data-[layout=fixed]/table:overflow-hidden group-data-[layout=fixed]/table:text-ellipsis",
  "bg-no-repeat [background-image:linear-gradient(var(--table-separator,transparent),var(--table-separator,transparent)),linear-gradient(var(--table-cell-tint,transparent),var(--table-cell-tint,transparent))] [background-size:var(--table-separator-width,100%)_1px,100%_100%]",
  "first:[--table-separator-width:calc(100%-1rem)] first:[--table-separator-x:right] last:[--table-separator-width:calc(100%-1rem)] last:[--table-separator-x:left] first:last:[--table-separator-width:calc(100%-2rem)] first:last:[--table-separator-x:center]",
  "group-data-sticky-column/table:first:sticky group-data-sticky-column/table:first:left-0 group-data-sticky-column/table:first:z-10 group-data-sticky-column/table:first:bg-(--table-surface)",
  "group-data-scrolled-x/table:first:shadow-[inset_-1px_0_var(--border-color-neutral-subtle)]",
]

export const tableCellSections: Record<TableSection, string> = {
  header:
    "h-9 font-normal whitespace-nowrap text-neutral-subtle [background-position:var(--table-separator-x,center)_bottom,center] group-data-[size=sm]/table:h-8 group-data-sticky-header/table:sticky group-data-sticky-header/table:top-0 group-data-sticky-header/table:z-20 group-data-sticky-header/table:bg-(--table-surface) group-data-sticky-header/table:first:z-30",
  // The last cell draws the row fill (hover, selected) once for the whole row, rounded and up to the separators:
  // its ::before spans the row, since the row is the nearest positioned box
  body: [
    "py-2.5 [background-position:var(--table-separator-x,center)_bottom,center] group-data-[size=sm]/table:py-1.5",
    "last:before:pointer-events-none last:before:absolute last:before:inset-0 last:before:-z-1 last:before:rounded-lg last:before:bg-(--table-row-tint,transparent)",
    "group-data-sticky-column/table:first:[--table-cell-tint:var(--table-row-tint,transparent)]",
  ].join(" "),
  footer:
    "py-2.5 font-medium [background-position:var(--table-separator-x,center)_top,center] group-data-[size=sm]/table:py-1.5",
}

export const tableAligns: Record<TableAlign, string> = {
  left: "text-left",
  center: "text-center",
  right: "text-right",
}
