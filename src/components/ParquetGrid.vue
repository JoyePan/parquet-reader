<script setup lang="ts">
import { computed, nextTick, ref } from "vue";
import { useI18n } from "vue-i18n";
import {
  cellKey,
  visibleCell,
  type CellAddress,
  type Column,
  type TableTab,
} from "../parquet";

const props = defineProps<{
  tab: TableTab;
  matches: Set<string>;
}>();
const emit = defineEmits<{
  select: [address: CellAddress];
  edit: [address: CellAddress];
  copy: [address: CellAddress];
  paste: [address: CellAddress];
  "set-null": [address: CellAddress];
  revert: [address: CellAddress];
  "delete-row": [row: number];
}>();
const { t } = useI18n();
const viewport = ref<HTMLElement>();
const numeric = /^(u?int|float|decimal)/i;
const contextMenu = ref<{
  x: number;
  y: number;
  address: CellAddress;
} | null>(null);

function closeContextMenu() {
  contextMenu.value = null;
}

function openContextMenu(event: MouseEvent, row: number, column: number) {
  select(row, column);
  const menuW = 180;
  const menuH = 228;
  const x = Math.min(event.clientX, window.innerWidth - menuW - 8);
  const y = Math.min(event.clientY, window.innerHeight - menuH - 8);
  contextMenu.value = { x: Math.max(8, x), y: Math.max(8, y), address: { row, column } };
}

function runMenuAction(
  action: "edit" | "copy" | "paste" | "set-null" | "revert" | "delete-row"
) {
  const target = contextMenu.value?.address;
  closeContextMenu();
  if (!target) return;
  if (action === "edit") emit("edit", target);
  else if (action === "copy") emit("copy", target);
  else if (action === "paste") emit("paste", target);
  else if (action === "set-null") emit("set-null", target);
  else if (action === "revert") emit("revert", target);
  else if (action === "delete-row") emit("delete-row", target.row);
}

const menuColumn = computed(() =>
  contextMenu.value
    ? props.tab.columns[contextMenu.value.address.column]
    : null
);
const menuChanged = computed(() =>
  contextMenu.value
    ? props.tab.edits.has(
        cellKey(contextMenu.value.address.row, contextMenu.value.address.column)
      )
    : false
);

function columnWidth(column: Column) {
  const base =
    column.dtype === "string"
      ? 164
      : numeric.test(column.dtype) || ["bool", "date"].includes(column.dtype)
        ? 106
        : 128;
  return Math.max(
    base,
    Math.min(220, Math.max(column.name.length, column.dtype.length) * 7 + 22)
  );
}

const indexWidth = computed(() =>
  Math.max(56, props.tab.rowCount.toLocaleString().length * 7 + 16)
);
const tableWidth = computed(() =>
  props.tab.columns.reduce(
    (total, column) => total + columnWidth(column),
    indexWidth.value
  )
);

function select(row: number, column: number) {
  emit("select", { row, column });
}

function locate(address: CellAddress, focus = false) {
  const cell = viewport.value?.querySelector<HTMLElement>(
    `[data-cell="${cellKey(address.row, address.column)}"]`
  );
  cell?.scrollIntoView({ block: "nearest", inline: "nearest" });
  if (focus) cell?.focus({ preventScroll: true });
}

function locateColumn(column: number) {
  viewport.value
    ?.querySelector<HTMLElement>(`[data-column="${column}"]`)
    ?.scrollIntoView({ block: "nearest", inline: "nearest" });
}

function resetScroll() {
  if (viewport.value) viewport.value.scrollTop = 0;
}

defineExpose({ locate, locateColumn, resetScroll });

async function onKey(event: KeyboardEvent, row: number, column: number) {
  if (event.key === "Escape" && contextMenu.value) {
    event.preventDefault();
    closeContextMenu();
    return;
  }
  if ((event.ctrlKey || event.metaKey) && !event.altKey) {
    const key = event.key.toLowerCase();
    if (key === "c") {
      event.preventDefault();
      emit("copy", { row, column });
    } else if (key === "v") {
      event.preventDefault();
      emit("paste", { row, column });
    }
    return;
  }
  if (event.altKey) return;
  const firstRow = props.tab.page.offset;
  const lastRow = firstRow + props.tab.page.rows.length - 1;
  const lastCol = props.tab.columns.length - 1;
  if (event.key === "Enter" || event.key === "F2") {
    event.preventDefault();
    emit("edit", { row, column });
    return;
  }
  if (event.key === "Delete") {
    const col = props.tab.columns[column];
    if (col?.editable && col.nullable) {
      event.preventDefault();
      emit("set-null", { row, column });
    }
    return;
  }
  let next: CellAddress | null = null;
  if (event.key === "Tab") {
    event.preventDefault();
    if (event.shiftKey) {
      if (column > 0) next = { row, column: column - 1 };
      else if (row > firstRow) next = { row: row - 1, column: lastCol };
    } else {
      if (column < lastCol) next = { row, column: column + 1 };
      else if (row < lastRow) next = { row: row + 1, column: 0 };
    }
  } else if (event.key === "Home") {
    event.preventDefault();
    next = { row, column: 0 };
  } else if (event.key === "End") {
    event.preventDefault();
    next = { row, column: lastCol };
  } else {
    const deltas: Record<string, [number, number]> = {
      ArrowUp: [-1, 0],
      ArrowDown: [1, 0],
      ArrowLeft: [0, -1],
      ArrowRight: [0, 1],
    };
    const delta = deltas[event.key];
    if (!delta) return;
    event.preventDefault();
    next = {
      row: Math.max(firstRow, Math.min(lastRow, row + delta[0])),
      column: Math.max(0, Math.min(lastCol, column + delta[1])),
    };
  }
  if (!next) return;
  emit("select", next);
  await nextTick();
  locate(next, true);
}
</script>

<template>
  <div ref="viewport" class="grid-scroll">
    <table
      v-if="tab.columns.length"
      :aria-label="t('parquet.table')"
      :style="{ width: tableWidth + 'px' }"
    >
      <colgroup>
        <col :style="{ width: indexWidth + 'px' }" />
        <col
          v-for="(field, column) in tab.columns"
          :key="column"
          :style="{ width: columnWidth(field) + 'px' }"
        />
      </colgroup>
      <thead>
        <tr>
          <th class="row-index" scope="col">#</th>
          <th
            v-for="(field, column) in tab.columns"
            :key="column"
            scope="col"
            :data-column="column"
            :title="field.name + ' · ' + field.dtype"
          >
            <span class="column-name">{{ field.name }}</span>
            <span class="column-type">{{ field.dtype }}</span>
          </th>
        </tr>
      </thead>
      <tbody>
        <tr
          v-for="(values, localRow) in tab.page.rows"
          :key="tab.page.offset + localRow"
        >
          <th class="row-index" scope="row">
            {{ (tab.page.offset + localRow + 1).toLocaleString() }}
          </th>
          <td
            v-for="(_, column) in values"
            :key="column"
            :data-cell="cellKey(tab.page.offset + localRow, column)"
            :tabindex="
              (tab.selected?.row === tab.page.offset + localRow &&
                tab.selected.column === column) ||
                (!tab.selected && localRow === 0 && column === 0)
                ? 0
                : -1
            "
            :class="{
              numeric: numeric.test(tab.columns[column].dtype),
              selected:
                tab.selected?.row === tab.page.offset + localRow &&
                tab.selected.column === column,
              match: matches.has(cellKey(tab.page.offset + localRow, column)),
              changed: tab.edits.has(
                cellKey(tab.page.offset + localRow, column)
              ),
            }"
            @click="select(tab.page.offset + localRow, column)"
            @focus="select(tab.page.offset + localRow, column)"
            @keydown="onKey($event, tab.page.offset + localRow, column)"
            @contextmenu.prevent="
              openContextMenu($event, tab.page.offset + localRow, column)
            "
            @dblclick="
              emit('edit', { row: tab.page.offset + localRow, column })
            "
          >
            <span
              v-if="
                visibleCell(tab, tab.page.offset + localRow, column) === null
              "
              class="null"
            >NULL</span
            >
            <span v-else class="cell-text">{{
              visibleCell(tab, tab.page.offset + localRow, column)
            }}</span>
          </td>
        </tr>
      </tbody>
    </table>
    <div v-if="!tab.page.rows.length" class="empty-rows">
      {{ t("parquet.emptyTable") }}
    </div>
    <div
      v-if="contextMenu"
      class="cell-menu-overlay"
      @click="closeContextMenu"
      @contextmenu.prevent="closeContextMenu"
    ></div>
    <div
      v-if="contextMenu"
      class="cell-menu"
      role="menu"
      :style="{ left: contextMenu.x + 'px', top: contextMenu.y + 'px' }"
    >
      <button
        role="menuitem"
        :disabled="!menuColumn?.editable"
        @click="runMenuAction('edit')"
      >
        {{ t("parquet.editCell") }}
      </button>
      <button role="menuitem" @click="runMenuAction('copy')">
        {{ t("parquet.copyCell") }}
      </button>
      <button
        role="menuitem"
        :disabled="!menuColumn?.editable"
        @click="runMenuAction('paste')"
      >
        {{ t("parquet.pasteCell") }}
      </button>
      <button
        role="menuitem"
        :disabled="!menuColumn?.editable || !menuColumn?.nullable"
        @click="runMenuAction('set-null')"
      >
        {{ t("parquet.setNull") }}
      </button>
      <button
        v-if="menuChanged"
        role="menuitem"
        @click="runMenuAction('revert')"
      >
        {{ t("parquet.revertCell") }}
      </button>
      <div class="cell-menu-sep"></div>
      <button
        role="menuitem"
        class="danger"
        @click="runMenuAction('delete-row')"
      >
        {{
          t("parquet.deleteRow", {
            row: (contextMenu.address.row + 1).toLocaleString(),
          })
        }}
      </button>
    </div>
  </div>
</template>

<style scoped>
.grid-scroll {
  height: 100%;
  overflow: auto;
  scroll-padding: 48px 8px 8px 62px;
}
table {
  border-spacing: 0;
  table-layout: fixed;
  min-width: 100%;
  font-size: 13px;
  color: var(--fg);
}
th,
td {
  border-right: 1px solid var(--table-border);
  border-bottom: 1px solid var(--table-border);
}
thead th {
  position: sticky;
  top: 0;
  z-index: 2;
  height: 45px;
  box-sizing: border-box;
  padding: 6px 10px;
  text-align: left;
  font-weight: 600;
  background: var(--bg-toolbar);
}
.column-name,
.column-type,
.cell-text {
  display: block;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: pre;
}
.column-type {
  font-size: 10.5px;
  font-weight: 400;
  margin-top: 2px;
  color: var(--fg-muted);
}
.row-index {
  position: sticky;
  left: 0;
  z-index: 1;
  width: 56px;
  min-width: 56px;
  box-sizing: border-box;
  padding: 0 8px;
  text-align: right;
  font-weight: 400;
  color: var(--fg-muted);
  background: var(--bg-toolbar);
  font-size: 11px;
  font-variant-numeric: tabular-nums;
  white-space: nowrap;
}
thead .row-index {
  z-index: 3;
}
td {
  position: relative;
  box-sizing: border-box;
  height: 30px;
  padding: 0 10px;
  cursor: cell;
}
td.numeric {
  text-align: right;
  font-variant-numeric: tabular-nums;
}
tbody tr:nth-child(even) {
  background: var(--table-stripe);
}
tbody tr:hover td {
  background: var(--bg-btn-hover);
}
td.match,
tbody tr:hover td.match {
  background: var(--bg-active);
}
td.changed::after {
  content: "";
  position: absolute;
  top: 3px;
  right: 3px;
  width: 4px;
  height: 4px;
  border-radius: 50%;
  background: var(--link);
}
td.selected,
td:focus-visible {
  outline: 1px solid var(--link);
  outline-offset: -1px;
  background: var(--bg-active);
}
tbody tr:hover td.selected {
  background: var(--bg-active);
}
.null {
  color: var(--fg-muted);
  font-size: 11px;
  font-style: italic;
}
.empty-rows {
  padding: 28px 12px;
  color: var(--fg-muted);
  text-align: center;
  font-size: 13px;
}
.cell-menu-overlay {
  position: fixed;
  inset: 0;
  z-index: 40;
}
.cell-menu {
  position: fixed;
  z-index: 50;
  display: flex;
  flex-direction: column;
  min-width: 156px;
  padding: 4px;
  background: var(--shell-export-bg);
  border: 1px solid var(--border);
  border-radius: 8px;
  box-shadow: 0 8px 24px rgb(0 0 0 / 18%);
}
.cell-menu button {
  padding: 7px 10px;
  border: 0;
  border-radius: 5px;
  background: transparent;
  color: var(--fg);
  text-align: left;
  font: inherit;
  font-size: 12.5px;
  cursor: pointer;
}
.cell-menu button:hover:not(:disabled) {
  background: var(--shell-export-hover-bg);
}
.cell-menu button:disabled {
  opacity: 0.42;
  cursor: default;
}
.cell-menu-sep {
  height: 1px;
  margin: 4px 2px;
  background: var(--border);
}
.cell-menu button.danger {
  color: var(--mdr-danger);
}
</style>
