<script setup lang="ts">
import { computed, nextTick, onMounted, onUnmounted, ref, watch } from "vue";
import { useI18n } from "vue-i18n";
import { invoke } from "@tauri-apps/api/core";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import {
  getCurrentWebviewWindow,
  WebviewWindow,
} from "@tauri-apps/api/webviewWindow";
import { ask, open, save } from "@tauri-apps/plugin-dialog";
import { revealItemInDir } from "@tauri-apps/plugin-opener";
import BatchReplaceDialog from "./components/BatchReplaceDialog.vue";
import CellEditor from "./components/CellEditor.vue";
import NewParquetDialog, {
  type NewColumnDefinition,
} from "./components/NewParquetDialog.vue";
import RowEditorDialog from "./components/RowEditorDialog.vue";
import SettingsDialog from "./components/SettingsDialog.vue";
import FileTree from "./components/FileTree.vue";
import FindBar from "./components/FindBar.vue";
import ParquetGrid from "./components/ParquetGrid.vue";
import TabBar from "./components/TabBar.vue";
import ToolIcon from "./components/ToolIcon.vue";
import UnsavedChangesDialog from "./components/UnsavedChangesDialog.vue";
import { useFileTree } from "./composables/useFileTree";
import { useHistory } from "./composables/useHistory";
import { useResizable } from "./composables/useResizable";
import { useTheme } from "./composables/useTheme";
import { persistLocale, type AppLocale } from "./i18n";
import type { ThemeMode } from "./composables/useTheme";
import {
  cellKey,
  visibleCell,
  type CellAddress,
  type CellValue,
  type FileSnapshot,
  type Page,
  type TableInfo,
  type TableTab,
} from "./parquet";

const { t, locale } = useI18n();
const currentLocale = computed(() => locale.value as AppLocale);
const { themeMode } = useTheme();
const themeIcons = {
  system: "systemTheme",
  light: "sun",
  dark: "moon",
} as const;
const folder = useFileTree();
const { rootDir, tree, loading: treeLoading, error: treeError } = folder;
const { recent, pushRecent, clearRecent } = useHistory();
const { width: leftWidth, startResize: resizeLeft } = useResizable(
  "parquet-reader-left-width",
  216
);
const { width: rightWidth, startResize: resizeRight } = useResizable(
  "parquet-reader-right-width",
  234,
  { inverse: true }
);
const showLeft = ref(localStorage.getItem("parquet-reader-show-tree") !== "0");
const showRight = ref(
  localStorage.getItem("parquet-reader-show-inspector") !== "0"
);
const leftMode = ref<"files" | "schema">("files");
watch(showLeft, (value) =>
  localStorage.setItem("parquet-reader-show-tree", value ? "1" : "0")
);
watch(showRight, (value) =>
  localStorage.setItem("parquet-reader-show-inspector", value ? "1" : "0")
);

const filters = [{ name: "Parquet", extensions: ["parquet", "parq"] }];
const newTableVisible = ref(false);
const settingsVisible = ref(false);
const addRowVisible = ref(false);
const addRowError = ref("");
const batchReplaceVisible = ref(false);
const batchReplaceError = ref("");
const newTableError = ref("");
const zoom = ref(Number(localStorage.getItem("parquet-reader-zoom")) || 1);
const zoomPercent = computed(() => Math.round(zoom.value * 100));
const showExportMenu = ref(false);
const tabs = ref<TableTab[]>([]);
const activeId = ref("");
const active = computed(() =>
  tabs.value.find((tab) => tab.id === activeId.value)
);
const grid = ref<InstanceType<typeof ParquetGrid>>();
const busy = ref(false);
const opening = ref(false);
const dropping = ref(false);
const error = ref("");
const status = ref("");
const editor = ref<CellAddress | null>(null);
const editError = ref("");
const query = ref("");
const findOpen = ref(false);
const caseSensitive = ref(false);
const matchIndex = ref(-1);
const jump = ref("");
const pageNumber = computed(() =>
  active.value ? active.value.page.offset / active.value.pageSize + 1 : 1
);
const pageCount = computed(() =>
  active.value
    ? Math.max(1, Math.ceil(active.value.rowCount / active.value.pageSize))
    : 1
);
watch(
  [pageNumber, activeId],
  () => {
    jump.value = String(pageNumber.value);
  },
  { immediate: true }
);

type Choice = "save" | "discard" | "cancel";
const confirmation = ref<{
  tab: TableTab;
  reload: boolean;
  resolve: (choice: Choice) => void;
}>();
const windows = navigator.userAgent.includes("Windows");
const unlisten: UnlistenFn[] = [];
const currentWindow = getCurrentWebviewWindow();

function basename(path: string) {
  return path.split(/[\\/]/).pop() || path;
}
function directory(path: string) {
  return path.slice(0, path.length - basename(path).length);
}
function samePath(a: string, b: string) {
  return windows ? a.toLowerCase() === b.toLowerCase() : a === b;
}
function format(value: number) {
  return value.toLocaleString(locale.value);
}
function details(reason: unknown) {
  return reason instanceof Error ? reason.message : String(reason);
}

function setZoom(value: number) {
  const next = Math.max(0.7, Math.min(1.5, Math.round(value * 10) / 10));
  zoom.value = next;
  localStorage.setItem("parquet-reader-zoom", String(next));
}

function onWheel(event: WheelEvent) {
  if (!event.ctrlKey && !event.metaKey) return;
  event.preventDefault();
  if (settingsVisible.value || newTableVisible.value || confirmation.value)
    return;
  setZoom(zoom.value + (event.deltaY < 0 ? 0.1 : -0.1));
}

function setTheme(value: ThemeMode) {
  themeMode.value = value;
}
function setLocale(value: AppLocale) {
  locale.value = value;
  persistLocale(value);
}
function toggleTheme() {
  themeMode.value =
    themeMode.value === "system"
      ? "light"
      : themeMode.value === "light"
        ? "dark"
        : "system";
}
function toggleLocale() {
  const next: AppLocale = locale.value === "zh-CN" ? "en-US" : "zh-CN";
  locale.value = next;
  persistLocale(next);
}
watch(
  locale,
  (value) => {
    document.documentElement.lang = value;
  },
  { immediate: true }
);

async function perform(task: () => Promise<void>) {
  if (busy.value || opening.value || confirmation.value || editor.value) return;
  busy.value = true;
  error.value = "";
  status.value = "";
  try {
    await task();
  } catch (reason) {
    error.value = details(reason);
  } finally {
    busy.value = false;
  }
}

function activate(id: string) {
  if (id === activeId.value) return;
  activeId.value = id;
  showExportMenu.value = false;
  matchIndex.value = -1;
  status.value = "";
}

const openQueue: string[] = [];
async function loadFiles(paths: string[]) {
  openQueue.push(...paths);
  await drainFiles();
}
async function drainFiles() {
  if (
    opening.value ||
    busy.value ||
    editor.value ||
    confirmation.value ||
    !openQueue.length
  )
    return;
  opening.value = true;
  error.value = "";
  try {
    while (openQueue.length) {
      const path = openQueue.shift()!;
      try {
        const alreadyOpen = tabs.value.find((tab) => samePath(tab.path, path));
        if (alreadyOpen) {
          activate(alreadyOpen.id);
          continue;
        }
        const info = await invoke<TableInfo>("open_parquet", { path });
        const existing = tabs.value.find((tab) =>
          samePath(tab.path, info.file.path)
        );
        if (existing) {
          activate(existing.id);
          continue;
        }
        const tab: TableTab = {
          ...info,
          id: crypto.randomUUID(),
          path: info.file.path,
          isDirty: false,
          selected: null,
          edits: new Map(),
          undoStack: [],
          redoStack: [],
        };
        tabs.value.push(tab);
        activate(tab.id);
        leftMode.value = rootDir.value ? "files" : "schema";
        pushRecent(tab.path);
      } catch (reason) {
        error.value = t("parquet.openFailed", {
          name: basename(path),
          reason: details(reason),
        });
      }
    }
  } finally {
    opening.value = false;
  }
}
watch([busy, editor, confirmation], () => {
  void drainFiles();
});

function pickFile() {
  return perform(async () => {
    const picked = await open({ multiple: true, filters });
    if (picked) openQueue.push(...picked);
  });
}

function pickFolder() {
  return perform(async () => {
    if (await folder.openFolder()) {
      showLeft.value = true;
      leftMode.value = "files";
    }
  });
}

function withExtension(path: string, extension: "csv" | "xlsx") {
  const name = basename(path);
  const dot = name.lastIndexOf(".");
  const stem = dot > 0 ? path.slice(0, path.length - name.length + dot) : path;
  return `${stem}.${extension}`;
}

function exportTable(format: "csv" | "xlsx") {
  showExportMenu.value = false;
  return perform(async () => {
    const tab = active.value;
    if (!tab) return;
    const filterName = format === "csv" ? t("parquet.csv") : t("parquet.xlsx");
    const picked = await save({
      defaultPath: withExtension(tab.path, format),
      filters: [{ name: filterName, extensions: [format] }],
    });
    if (!picked) return;
    await invoke("export_parquet", {
      file: tab.file,
      edits: [...tab.edits.values()],
      destination: withExtension(picked, format),
      format,
    });
    status.value = t("parquet.exported", { format: filterName });
  });
}

async function createNewTable(columns: NewColumnDefinition[]) {
  if (busy.value || opening.value) return;
  busy.value = true;
  newTableError.value = "";
  try {
    const path = await save({ defaultPath: "untitled.parquet", filters });
    if (!path) return;
    const info = await invoke<TableInfo>("create_parquet", { path, columns });
    newTableVisible.value = false;
    if (rootDir.value) await folder.refresh();
    await loadFiles([info.file.path]);
  } catch (reason) {
    newTableError.value = details(reason);
  } finally {
    busy.value = false;
  }
}

function applyTableUpdate(tab: TableTab, info: TableInfo) {
  Object.assign(tab, info, {
    selected: null,
    isDirty: false,
    edits: new Map(),
    undoStack: [],
    redoStack: [],
  });
}

async function submitAddRow(values: CellValue[]) {
  const tab = active.value;
  if (!tab || busy.value || opening.value) return;
  busy.value = true;
  addRowError.value = "";
  try {
    const info = await invoke<TableInfo>("append_parquet_row", {
      file: tab.file,
      edits: [...tab.edits.values()],
      values,
    });
    const lastOffset =
      info.rowCount > 0
        ? Math.floor((info.rowCount - 1) / info.pageSize) * info.pageSize
        : 0;
    if (lastOffset) {
      info.page = await invoke<Page>("read_parquet_page", {
        file: info.file,
        offset: lastOffset,
      });
    }
    applyTableUpdate(tab, info);
    addRowVisible.value = false;
    if (info.rowCount > 0) select({ row: info.rowCount - 1, column: 0 });
    status.value = t("parquet.rowAdded");
  } catch (reason) {
    addRowError.value = details(reason);
  } finally {
    busy.value = false;
  }
}

async function deleteRow(row: number) {
  const tab = active.value;
  if (!tab || busy.value || opening.value || confirmation.value) return;
  const confirmed = await ask(
    t("parquet.deleteRowConfirm", { row: format(row + 1) }),
    { title: t("parquet.deleteRow", { row: format(row + 1) }), kind: "warning" }
  );
  if (!confirmed) return;
  await perform(async () => {
    const prevOffset = tab.page.offset;
    const info = await invoke<TableInfo>("delete_parquet_row", {
      file: tab.file,
      edits: [...tab.edits.values()],
      row,
    });
    const nextOffset =
      info.rowCount === 0
        ? 0
        : prevOffset < info.rowCount
          ? prevOffset
          : Math.floor((info.rowCount - 1) / info.pageSize) * info.pageSize;
    if (nextOffset) {
      info.page = await invoke<Page>("read_parquet_page", {
        file: info.file,
        offset: nextOffset,
      });
    }
    applyTableUpdate(tab, info);
    status.value = t("parquet.rowDeleted", { row: format(row + 1) });
  });
}

async function submitBatchReplace(payload: {
  find: string;
  replace: string;
  column: number | null;
  caseSensitive: boolean;
  wholeCell: boolean;
}) {
  const tab = active.value;
  if (!tab || busy.value || opening.value) return;
  busy.value = true;
  batchReplaceError.value = "";
  try {
    const res = await invoke<{ table: TableInfo; replaced: number }>(
      "batch_replace_parquet",
      {
        request: {
          file: tab.file,
          edits: [...tab.edits.values()],
          find: payload.find,
          replace: payload.replace,
          column: payload.column,
          caseSensitive: payload.caseSensitive,
          wholeCell: payload.wholeCell,
        },
      }
    );
    if (res.replaced === 0) {
      batchReplaceVisible.value = false;
      status.value = t("parquet.replaceNone");
      return;
    }
    const prevOffset = tab.page.offset;
    if (prevOffset > 0 && prevOffset < res.table.rowCount) {
      res.table.page = await invoke<Page>("read_parquet_page", {
        file: res.table.file,
        offset: prevOffset,
      });
    }
    applyTableUpdate(tab, res.table);
    batchReplaceVisible.value = false;
    status.value = t("parquet.replacedCount", {
      count: format(res.replaced),
    });
  } catch (reason) {
    batchReplaceError.value = details(reason);
  } finally {
    busy.value = false;
  }
}

async function movePage(page: number) {
  await perform(async () => {
    const tab = active.value;
    if (
      !tab ||
      !Number.isInteger(page) ||
      page < 1 ||
      page > pageCount.value ||
      page === pageNumber.value
    )
      return;
    tab.page = await invoke<Page>("read_parquet_page", {
      file: tab.file,
      offset: (page - 1) * tab.pageSize,
    });
    tab.selected = null;
    await nextTick();
    grid.value?.resetScroll();
  });
  jump.value = String(pageNumber.value);
}

function select(address: CellAddress) {
  if (active.value) active.value.selected = address;
}
const selectedColumn = computed(() => {
  const tab = active.value;
  return tab?.selected ? tab.columns[tab.selected.column] : null;
});
const selectedValue = computed(() => {
  const tab = active.value;
  return tab?.selected
    ? visibleCell(tab, tab.selected.row, tab.selected.column)
    : null;
});
const selectedChanged = computed(() => {
  const tab = active.value;
  return tab?.selected
    ? tab.edits.has(cellKey(tab.selected.row, tab.selected.column))
    : false;
});
const canUndo = computed(() => (active.value?.undoStack.length ?? 0) > 0);
const canRedo = computed(() => (active.value?.redoStack.length ?? 0) > 0);

function recordCellEdit(
  tab: TableTab,
  row: number,
  column: number,
  nextEdit: { row: number; column: number; value: CellValue } | undefined
) {
  const key = cellKey(row, column);
  const before = tab.edits.get(key);
  if (before?.value === nextEdit?.value && Boolean(before) === Boolean(nextEdit))
    return;
  if (nextEdit) tab.edits.set(key, nextEdit);
  else tab.edits.delete(key);
  tab.undoStack.push({ row, column, before, after: nextEdit });
  if (tab.undoStack.length > 200) tab.undoStack.shift();
  tab.redoStack = [];
  tab.isDirty = tab.edits.size > 0;
}

function undoEdit() {
  const tab = active.value;
  if (!tab || !tab.undoStack.length || busy.value || editor.value) return;
  const entry = tab.undoStack.pop()!;
  const key = cellKey(entry.row, entry.column);
  if (entry.before) tab.edits.set(key, entry.before);
  else tab.edits.delete(key);
  tab.redoStack.push(entry);
  tab.isDirty = tab.edits.size > 0;
  status.value = t("parquet.undone");
  if (
    entry.row >= tab.page.offset &&
    entry.row < tab.page.offset + tab.page.rows.length
  ) {
    select({ row: entry.row, column: entry.column });
  }
}

function redoEdit() {
  const tab = active.value;
  if (!tab || !tab.redoStack.length || busy.value || editor.value) return;
  const entry = tab.redoStack.pop()!;
  const key = cellKey(entry.row, entry.column);
  if (entry.after) tab.edits.set(key, entry.after);
  else tab.edits.delete(key);
  tab.undoStack.push(entry);
  tab.isDirty = tab.edits.size > 0;
  status.value = t("parquet.redone");
  if (
    entry.row >= tab.page.offset &&
    entry.row < tab.page.offset + tab.page.rows.length
  ) {
    select({ row: entry.row, column: entry.column });
  }
}

async function copyCell(address: CellAddress) {
  const tab = active.value;
  if (!tab) return;
  const value = visibleCell(tab, address.row, address.column);
  try {
    await navigator.clipboard.writeText(value ?? "");
    status.value = t("parquet.copied");
  } catch (reason) {
    error.value = details(reason);
  }
}

async function commitCellValue(
  tab: TableTab,
  address: CellAddress,
  value: CellValue
) {
  const original = tab.page.rows[address.row - tab.page.offset][address.column];
  if (original === value) {
    recordCellEdit(tab, address.row, address.column, undefined);
  } else {
    const edit = { row: address.row, column: address.column, value };
    await invoke("validate_parquet_cell", { file: tab.file, edit });
    recordCellEdit(tab, address.row, address.column, edit);
  }
}

async function pasteCell(address: CellAddress) {
  const tab = active.value;
  if (!tab || busy.value || opening.value || confirmation.value) return;
  const column = tab.columns[address.column];
  if (!column?.editable) return;
  busy.value = true;
  error.value = "";
  try {
    const text = await navigator.clipboard.readText();
    await commitCellValue(tab, address, text);
    select(address);
    status.value = t("parquet.pasted");
  } catch (reason) {
    error.value = t("parquet.pasteFailed", { reason: details(reason) });
  } finally {
    busy.value = false;
  }
}

function setCellNull(address: CellAddress) {
  const tab = active.value;
  if (!tab || busy.value || opening.value || confirmation.value) return;
  const column = tab.columns[address.column];
  if (!column?.editable || !column.nullable) return;
  const original = tab.page.rows[address.row - tab.page.offset][address.column];
  recordCellEdit(
    tab,
    address.row,
    address.column,
    original === null
      ? undefined
      : { row: address.row, column: address.column, value: null }
  );
  select(address);
}

function revertCell(address: CellAddress) {
  const tab = active.value;
  if (!tab || !tab.edits.has(cellKey(address.row, address.column))) return;
  recordCellEdit(tab, address.row, address.column, undefined);
  select(address);
  status.value = t("parquet.reverted");
}

function editCell(address: CellAddress) {
  const tab = active.value;
  if (
    !tab ||
    !tab.columns[address.column]?.editable ||
    busy.value ||
    opening.value ||
    confirmation.value
  )
    return;
  select(address);
  editError.value = "";
  editor.value = address;
}

async function applyCell(value: CellValue) {
  const tab = active.value;
  if (!tab || !editor.value || busy.value) return;
  const { row, column } = editor.value;
  busy.value = true;
  editError.value = "";
  try {
    await commitCellValue(tab, { row, column }, value);
    editor.value = null;
    await nextTick();
    grid.value?.locate({ row, column }, true);
  } catch (reason) {
    editError.value = details(reason);
  } finally {
    busy.value = false;
  }
}

async function writeTab(tab: TableTab, saveAs: boolean) {
  if (!tab.isDirty && !saveAs) return true;
  const destination = saveAs
    ? await save({ defaultPath: tab.path, filters })
    : null;
  if (saveAs && !destination) return false;
  if (
    destination &&
    tabs.value.some(
      (other) => other.id !== tab.id && samePath(other.path, destination)
    )
  ) {
    throw new Error(t("parquet.alreadyOpen"));
  }
  const file = await invoke<FileSnapshot>("save_parquet", {
    file: tab.file,
    edits: [...tab.edits.values()],
    destination,
  });
  // Retain the committed values if the follow-up read fails.
  const rows = tab.page.rows.map((row, index) =>
    row.map((_, column) => visibleCell(tab, tab.page.offset + index, column))
  );
  tab.file = file;
  tab.path = file.path;
  tab.page = { ...tab.page, rows };
  tab.edits.clear();
  tab.undoStack = [];
  tab.redoStack = [];
  tab.isDirty = false;
  pushRecent(tab.path);
  status.value = t("parquet.saved");
  tab.page = await invoke<Page>("read_parquet_page", {
    file,
    offset: tab.page.offset,
  });
  if (destination && rootDir.value) await folder.refresh();
  return true;
}

function saveActive(saveAs: boolean) {
  return perform(async () => {
    if (active.value) await writeTab(active.value, saveAs);
  });
}
function confirmTab(tab: TableTab, reload = false) {
  return new Promise<Choice>((resolve) => {
    confirmation.value = { tab, reload, resolve };
  });
}
function resolveConfirmation(choice: Choice) {
  const request = confirmation.value;
  confirmation.value = undefined;
  request?.resolve(choice);
}

function closeTabs(ids: string[]) {
  return perform(async () => {
    for (const id of ids) {
      const index = tabs.value.findIndex((tab) => tab.id === id);
      if (index < 0) continue;
      const tab = tabs.value[index];
      if (tab.isDirty) {
        const choice = await confirmTab(tab);
        if (
          choice === "cancel" ||
          (choice === "save" && !(await writeTab(tab, false)))
        )
          break;
      }
      tabs.value.splice(index, 1);
      if (activeId.value === id)
        activate(tabs.value[Math.min(index, tabs.value.length - 1)]?.id ?? "");
    }
  });
}

function refresh(id?: string) {
  return perform(async () => {
    if (rootDir.value && !id) await folder.refresh();
    const tab = id ? tabs.value.find((item) => item.id === id) : active.value;
    if (!tab) return;
    if (tab.isDirty) {
      const choice = await confirmTab(tab, true);
      if (
        choice === "cancel" ||
        (choice === "save" && !(await writeTab(tab, false)))
      )
        return;
    }
    const info = await invoke<TableInfo>("open_parquet", { path: tab.path });
    const offset = tab.page.offset < info.rowCount ? tab.page.offset : 0;
    if (offset)
      info.page = await invoke<Page>("read_parquet_page", {
        file: info.file,
        offset,
      });
    Object.assign(tab, info, {
      selected: null,
      isDirty: false,
      edits: new Map(),
      undoStack: [],
      redoStack: [],
    });
  });
}

function copyPath(path: string) {
  return perform(() => navigator.clipboard.writeText(path));
}

function openInNewWindow(path: string) {
  const window = new WebviewWindow("win-" + crypto.randomUUID(), {
    url: "index.html?file=" + encodeURIComponent(path),
    title: "PQ Reader",
    width: 1100,
    height: 760,
    minWidth: 600,
    minHeight: 400,
  });
  void window.once("tauri://error", (event) => {
    error.value = details(event.payload);
  });
}

const hits = computed(() => {
  const tab = active.value;
  if (!tab || !query.value || !findOpen.value) return [];
  const needle = caseSensitive.value
    ? query.value
    : query.value.toLocaleLowerCase();
  const matches: CellAddress[] = [];
  tab.page.rows.forEach((values, index) => {
    const row = tab.page.offset + index;
    values.forEach((_, column) => {
      const value = visibleCell(tab, row, column);
      if (
        value !== null &&
        (caseSensitive.value ? value : value.toLocaleLowerCase()).includes(
          needle
        )
      ) {
        matches.push({ row, column });
      }
    });
  });
  return matches;
});
const matchKeys = computed(
  () => new Set(hits.value.map(({ row, column }) => cellKey(row, column)))
);
watch(
  hits,
  () => {
    matchIndex.value = -1;
  },
  { flush: "sync" }
);

async function stepMatch(direction: number, start = false) {
  const candidates = hits.value;
  if (!candidates.length) return;
  const current = direction < 0 && matchIndex.value < 0 ? 0 : matchIndex.value;
  matchIndex.value = start
    ? 0
    : (current + direction + candidates.length) % candidates.length;
  const match = candidates[matchIndex.value];
  select(match);
  await nextTick();
  grid.value?.locate(match);
}

function onShortcut(event: KeyboardEvent) {
  if (
    editor.value ||
    confirmation.value ||
    newTableVisible.value ||
    settingsVisible.value ||
    addRowVisible.value ||
    batchReplaceVisible.value
  )
    return;
  if (event.key === "Escape") {
    if (showExportMenu.value) {
      showExportMenu.value = false;
      return;
    }
    if (findOpen.value) {
      findOpen.value = false;
      return;
    }
    return;
  }
  if (!(event.ctrlKey || event.metaKey)) return;
  switch (event.key.toLowerCase()) {
    case "n":
      event.preventDefault();
      newTableError.value = "";
      newTableVisible.value = true;
      break;
    case "0":
      event.preventDefault();
      void setZoom(1);
      break;
    case "+":
    case "=":
      event.preventDefault();
      void setZoom(zoom.value + 0.1);
      break;
    case "-":
    case "_":
      event.preventDefault();
      void setZoom(zoom.value - 0.1);
      break;
    case "o":
      event.preventDefault();
      void pickFile();
      break;
    case "s":
      event.preventDefault();
      void saveActive(event.shiftKey);
      break;
    case "f":
      event.preventDefault();
      if (active.value) findOpen.value = true;
      break;
    case "w":
      event.preventDefault();
      if (active.value) void closeTabs([activeId.value]);
      break;
    case "z":
      event.preventDefault();
      if (event.shiftKey) redoEdit();
      else undoEdit();
      break;
    case "y":
      event.preventDefault();
      redoEdit();
      break;
  }
}

async function drainPending() {
  await loadFiles(await invoke<string[]>("take_pending_open_files"));
}

onMounted(async () => {
  window.addEventListener("keydown", onShortcut);
  window.addEventListener("wheel", onWheel, { passive: false });
  try {
    unlisten.push(
      await currentWindow.onCloseRequested(async (event) => {
        if (busy.value || opening.value || editor.value || confirmation.value) {
          event.preventDefault();
        } else if (tabs.value.some((tab) => tab.isDirty)) {
          event.preventDefault();
          await closeTabs(tabs.value.map((tab) => tab.id));
          if (!tabs.value.length && !opening.value) await currentWindow.close();
        }
      })
    );
    unlisten.push(
      await currentWindow.onDragDropEvent((event) => {
        dropping.value =
          event.payload.type === "enter" || event.payload.type === "over";
        if (event.payload.type === "drop") void loadFiles(event.payload.paths);
      })
    );
    const path = new URLSearchParams(location.search).get("file");
    if (currentWindow.label === "main") {
      unlisten.push(
        await listen("parquet-reader://open-files", () => {
          void drainPending().catch((reason) => {
            error.value = details(reason);
          });
        })
      );
    }
    await folder.restoreRoot();
    if (path) await loadFiles([path]);
    if (currentWindow.label === "main") await drainPending();
  } catch (reason) {
    error.value = details(reason);
  }
});
onUnmounted(() => {
  window.removeEventListener("keydown", onShortcut);
  window.removeEventListener("wheel", onWheel);
  unlisten.forEach((stop) => stop());
});
</script>

<template>
  <div class="app">
    <header class="toolbar">
      <button
        class="btn icon"
        :disabled="busy"
        :title="t('parquet.newTable') + ' (Ctrl+N)'"
        :aria-label="t('parquet.newTable')"
        @click="
          newTableError = '';
          newTableVisible = true;
        "
      >
        <ToolIcon name="newFile" />
      </button>
      <button
        class="btn icon"
        :disabled="busy"
        :title="t('app.file') + ' (Ctrl+O)'"
        :aria-label="t('app.file')"
        @click="pickFile"
      >
        <ToolIcon name="openFile" />
      </button>
      <button
        class="btn icon"
        :disabled="busy"
        :title="t('app.folder')"
        :aria-label="t('app.folder')"
        @click="pickFolder"
      >
        <ToolIcon name="openFolder" />
      </button>
      <button
        v-if="rootDir || active"
        class="btn icon"
        :disabled="busy || opening || treeLoading"
        :title="t('tabs.refresh')"
        :aria-label="t('tabs.refresh')"
        @click="refresh()"
      >
        <ToolIcon name="refresh" />
      </button>
      <button
        v-if="rootDir"
        class="btn icon"
        :disabled="busy"
        :title="t('app.closeFolder')"
        :aria-label="t('app.closeFolder')"
        @click="folder.clearRoot()"
      >
        <ToolIcon name="closeFolder" />
      </button>
      <div class="filename" :title="active?.path">
        {{ active ? basename(active.path) : "PQ Reader" }}
      </div>
      <button
        class="btn icon"
        :disabled="!canUndo || busy || opening"
        :aria-label="t('parquet.undo')"
        :title="t('parquet.undo') + ' (Ctrl+Z)'"
        @click="undoEdit"
      >
        <ToolIcon name="undo" />
      </button>
      <button
        class="btn icon"
        :disabled="!canRedo || busy || opening"
        :aria-label="t('parquet.redo')"
        :title="t('parquet.redo') + ' (Ctrl+Y)'"
        @click="redoEdit"
      >
        <ToolIcon name="redo" />
      </button>
      <button
        class="btn icon"
        :disabled="!active?.isDirty || busy || opening"
        :aria-label="t('editor.save')"
        :title="t('editor.save') + ' (Ctrl+S)'"
        @click="saveActive(false)"
      >
        <ToolIcon name="save" />
      </button>
      <button
        class="btn icon"
        :disabled="!active || busy || opening"
        :aria-label="t('editor.saveAs')"
        :title="t('editor.saveAs') + ' (Ctrl+Shift+S)'"
        @click="saveActive(true)"
      >
        <ToolIcon name="saveAs" />
      </button>
      <button
        class="btn icon"
        :class="{ active: findOpen && active }"
        :disabled="!active"
        :aria-label="t('parquet.findPage')"
        :title="t('parquet.findPage') + ' (Ctrl+F)'"
        @click="findOpen = !findOpen"
      >
        <ToolIcon name="find" />
      </button>
      <button
        class="btn icon"
        :disabled="!active || busy || opening"
        :aria-label="t('parquet.batchReplace')"
        :title="t('parquet.batchReplace')"
        @click="
          batchReplaceError = '';
          batchReplaceVisible = true;
        "
      >
        <ToolIcon name="replace" />
      </button>
      <button
        class="btn icon"
        :disabled="!active || busy || opening"
        :aria-label="t('parquet.addRow')"
        :title="t('parquet.addRow')"
        @click="
          addRowError = '';
          addRowVisible = true;
        "
      >
        <ToolIcon name="addRow" />
      </button>
      <div class="export-wrap">
        <button
          class="btn icon"
          :class="{ active: showExportMenu }"
          :disabled="!active || busy || opening"
          :aria-expanded="showExportMenu"
          :aria-label="t('parquet.export')"
          :title="t('parquet.export')"
          @click="showExportMenu = !showExportMenu"
        >
          <ToolIcon name="export" />
        </button>
        <div v-if="showExportMenu" class="export-menu" role="menu" @click.stop>
          <button
            class="menu-item"
            role="menuitem"
            :disabled="busy || opening"
            @click="exportTable('xlsx')"
          >
            <span class="mi-label">{{ t("parquet.exportXlsx") }}</span>
          </button>
          <button
            class="menu-item"
            role="menuitem"
            :disabled="busy || opening"
            @click="exportTable('csv')"
          >
            <span class="mi-label">{{ t("parquet.exportCsv") }}</span>
          </button>
        </div>
      </div>
      <button
        class="btn icon"
        :class="{ active: settingsVisible }"
        :aria-label="t('parquet.settings')"
        :title="t('parquet.settings')"
        @click="settingsVisible = true"
      >
        <ToolIcon name="settings" />
      </button>
      <button
        class="btn icon"
        :class="{ active: showLeft }"
        :aria-pressed="showLeft"
        :aria-label="t('app.toggleSidebar')"
        :title="t('app.toggleSidebar')"
        @click="showLeft = !showLeft"
      >
        <ToolIcon name="sidebar" />
      </button>
      <button
        class="btn icon"
        :class="{ active: showRight }"
        :aria-pressed="showRight"
        :aria-label="t('parquet.toggleInspector')"
        :title="t('parquet.toggleInspector')"
        @click="showRight = !showRight"
      >
        <ToolIcon name="outline" />
      </button>
      <div class="zoom-tools" :title="t('parquet.zoom')">
        <button
          class="btn icon zoom-step"
          :aria-label="t('parquet.zoomOut')"
          :title="t('parquet.zoomOut') + ' (Ctrl+-)'"
          :disabled="zoom <= 0.7"
          @click="setZoom(zoom - 0.1)"
        >
          <ToolIcon name="zoomOut" />
        </button>
        <button
          class="btn zoom-label"
          :aria-label="t('parquet.zoomReset')"
          :title="t('parquet.zoomReset') + ' (Ctrl+0)'"
          @click="setZoom(1)"
        >
          {{ zoomPercent }}%
        </button>
        <button
          class="btn icon zoom-step"
          :aria-label="t('parquet.zoomIn')"
          :title="t('parquet.zoomIn') + ' (Ctrl++)'"
          :disabled="zoom >= 1.5"
          @click="setZoom(zoom + 0.1)"
        >
          <ToolIcon name="zoomIn" />
        </button>
      </div>
      <button
        class="btn icon"
        :aria-label="t('app.toggleTheme')"
        :title="t('app.toggleTheme') + ' · ' + t('parquet.theme.' + themeMode)"
        @click="toggleTheme"
      >
        <ToolIcon :name="themeIcons[themeMode]" />
      </button>
      <button
        class="btn lang"
        :aria-label="t('app.switchLanguage')"
        :title="t('app.switchLanguage')"
        @click="toggleLocale"
      >
        {{ locale === "zh-CN" ? "EN" : "中" }}
      </button>
    </header>
    <TabBar
      v-if="tabs.length"
      :tabs="tabs"
      :active-tab-id="activeId"
      @activate="activate"
      @close="closeTabs([$event])"
      @close-others="
        closeTabs(tabs.filter((tab) => tab.id !== $event).map((tab) => tab.id))
      "
      @close-all="closeTabs(tabs.map((tab) => tab.id))"
      @refresh="refresh"
      @reveal-file="perform(() => revealItemInDir($event))"
      @copy-path="copyPath"
      @open-in-new-window="openInNewWindow"
    />

    <main class="layout">
      <aside v-if="showLeft" class="left" :style="{ width: leftWidth + 'px' }">
        <div class="panel-tabs">
          <button
            class="tab"
            :class="{ active: leftMode === 'files' }"
            @click="leftMode = 'files'"
          >
            {{ t("app.files") }}
          </button>
          <button
            class="tab"
            :class="{ active: leftMode === 'schema' }"
            @click="leftMode = 'schema'"
          >
            {{ t("parquet.schema") }}
          </button>
        </div>
        <div v-if="leftMode === 'files'" class="panel-body">
          <div class="panel-header" :title="rootDir">
            <span>{{
              rootDir ? basename(rootDir) || rootDir : t("app.noFolder")
            }}</span
            ><span v-if="treeLoading">…</span>
          </div>
          <div v-if="treeError" class="panel-error" role="alert">
            {{ treeError }}
          </div>
          <div class="tree-scroll">
            <FileTree
              v-if="rootDir && tree.length"
              :nodes="tree"
              :current-path="active?.path ?? ''"
              @open="loadFiles([$event])"
            />
            <div v-else class="empty-tip">
              {{ rootDir ? t("parquet.noFiles") : t("parquet.openFolderHint") }}
            </div>
          </div>
        </div>
        <div v-else class="panel-body">
          <div class="tree-scroll">
            <button
              v-for="(column, index) in active?.columns ?? []"
              :key="index"
              class="field-row"
              :class="{ chosen: active?.selected?.column === index }"
              :title="column.name + ' · ' + column.dtype"
              @click="grid?.locateColumn(index)"
            >
              <span>{{ column.name }}</span
              ><small>{{ column.dtype }}{{ column.nullable ? "?" : "" }}</small>
            </button>
            <div v-if="!active" class="empty-tip">
              {{ t("parquet.schemaHint") }}
            </div>
          </div>
        </div>
      </aside>
      <div v-if="showLeft" class="resizer" @pointerdown="resizeLeft"></div>

      <section class="viewer">
        <div v-if="error" class="error" role="alert">
          <span>{{ error }}</span
          ><button
            class="btn"
            :aria-label="t('tabs.close')"
            @click="error = ''"
          >
            ×
          </button>
        </div>
        <ParquetGrid
          v-if="active"
          :key="active.id"
          ref="grid"
          :tab="active"
          :matches="matchKeys"
          :style="{ zoom }"
          @select="select"
          @edit="editCell"
          @copy="copyCell"
          @paste="pasteCell"
          @set-null="setCellNull"
          @revert="revertCell"
          @delete-row="deleteRow"
        />
        <div v-else class="empty">
          <div class="empty-title">PQ Reader</div>
          <div class="empty-hint">
            {{ opening ? t("parquet.opening") : t("parquet.emptyHint") }}
          </div>
          <div class="shortcut-hint">
            Ctrl+N / Ctrl+O · Ctrl+S · Ctrl+Z · Ctrl+F
          </div>
          <button class="btn" :disabled="busy || opening" @click="pickFile">
            <ToolIcon name="openFile" />{{ t("parquet.open") }}
          </button>
          <div v-if="recent.length" class="recent-files">
            <div class="recent-title">{{ t("app.recentFiles") }}</div>
            <button
              v-for="item in recent.slice(0, 6)"
              :key="item.path"
              class="recent-item"
              :title="item.path"
              @click="loadFiles([item.path])"
            >
              <span class="recent-name">{{ item.name }}</span
              ><span class="recent-path">{{ directory(item.path) }}</span>
            </button>
            <button class="recent-clear" @click="clearRecent">
              {{ t("app.clearRecent") }}
            </button>
          </div>
        </div>
      </section>

      <div v-if="showRight" class="resizer" @pointerdown="resizeRight"></div>
      <aside
        v-if="showRight"
        class="right"
        :style="{ width: rightWidth + 'px' }"
      >
        <div class="panel-header">{{ t("parquet.inspector") }}</div>
        <div v-if="active?.selected && selectedColumn" class="inspector">
          <div class="cell-address">
            {{
              t("parquet.rowNumber", { row: format(active.selected.row + 1) })
            }}
          </div>
          <div class="cell-field">{{ selectedColumn.name }}</div>
          <div class="cell-type">
            {{ selectedColumn.dtype }} ·
            {{
              t(
                selectedColumn.nullable
                  ? "parquet.nullable"
                  : "parquet.required"
              )
            }}
          </div>
          <pre
            class="cell-value"
            :class="{ muted: selectedValue === null || selectedValue === '' }"
          >{{
              selectedValue === null
                ? "NULL"
                : selectedValue === ""
                  ? t("parquet.emptyString")
                  : selectedValue
          }}</pre
          >
          <div class="inspector-actions">
            <button
              v-if="selectedColumn.editable"
              class="btn action-btn"
              :disabled="busy || opening"
              :title="t('parquet.editCell') + ' (F2)'"
              @click="editCell(active.selected)"
            >
              <ToolIcon name="edit" />{{ t("parquet.edit") }}
            </button>
            <button
              class="btn action-btn"
              :title="t('parquet.copyCell') + ' (Ctrl+C)'"
              @click="copyCell(active.selected)"
            >
              <ToolIcon name="copy" />{{ t("parquet.copyCell") }}
            </button>
            <button
              v-if="selectedColumn.editable"
              class="btn action-btn"
              :disabled="busy || opening"
              :title="t('parquet.pasteCell') + ' (Ctrl+V)'"
              @click="pasteCell(active.selected)"
            >
              <ToolIcon name="paste" />{{ t("parquet.pasteCell") }}
            </button>
            <button
              v-if="selectedChanged"
              class="btn action-btn"
              :disabled="busy || opening"
              :title="t('parquet.revertCell')"
              @click="revertCell(active.selected)"
            >
              <ToolIcon name="revert" />{{ t("parquet.revertCell") }}
            </button>
          </div>
          <span v-if="selectedColumn.editable" class="muted">{{
            t("parquet.doubleClickToEdit")
          }}</span>
          <span v-else class="muted">{{ t("parquet.readOnlyType") }}</span>
        </div>
        <div v-else class="empty-tip">{{ t("parquet.inspectorHint") }}</div>
      </aside>
    </main>

    <footer v-if="active" class="statusbar">
      <span>{{ t("parquet.rows", { count: format(active.rowCount) }) }}</span
      ><span class="sb-dot">·</span>
      <span>{{
        t("parquet.columns", { count: format(active.columns.length) })
      }}</span>
      <template v-if="active.isDirty">
        <span class="sb-dot">·</span
        ><span>{{
          t("parquet.edits", { count: format(active.edits.size) })
        }}</span>
      </template>
      <span
        v-if="status || opening || busy"
        class="status-message"
        role="status"
      >{{ status || t("parquet.working") }}</span
      >
      <form class="pagination" @submit.prevent="movePage(Number(jump))">
        <span class="range" v-if="active.rowCount"
        >{{ format(active.page.offset + 1) }}–{{
          format(active.page.offset + active.page.rows.length)
        }}</span
        >
        <button
          class="btn page-btn"
          type="button"
          :disabled="busy || opening || pageNumber === 1"
          :aria-label="t('parquet.previousPage')"
          :title="t('parquet.previousPage')"
          @click="movePage(pageNumber - 1)"
        >
          ‹
        </button>
        <input
          v-model="jump"
          :aria-label="t('parquet.page')"
          :title="t('parquet.page')"
          inputmode="numeric"
          :disabled="busy || opening || pageCount === 1"
          @focus="($event.target as HTMLInputElement).select()"
        />
        <span>/ {{ format(pageCount) }}</span>
        <button
          class="btn page-btn"
          type="button"
          :disabled="busy || opening || pageNumber === pageCount"
          :aria-label="t('parquet.nextPage')"
          :title="t('parquet.nextPage')"
          @click="movePage(pageNumber + 1)"
        >
          ›
        </button>
      </form>
    </footer>

    <FindBar
      v-if="active"
      :visible="findOpen"
      :query="query"
      :case-sensitive="caseSensitive"
      :total="hits.length"
      :active-index="matchIndex < 0 ? 0 : matchIndex"
      @update:query="query = $event"
      @update:case-sensitive="caseSensitive = $event"
      @search="stepMatch(1, true)"
      @next="stepMatch(1)"
      @prev="stepMatch(-1)"
      @close="findOpen = false"
    />
    <NewParquetDialog
      :visible="newTableVisible"
      :busy="busy"
      :error="newTableError"
      @create="createNewTable"
      @close="newTableVisible = false"
    />
    <RowEditorDialog
      v-if="active"
      :visible="addRowVisible"
      :columns="active.columns"
      :busy="busy"
      :error="addRowError"
      @submit="submitAddRow"
      @close="addRowVisible = false"
    />
    <BatchReplaceDialog
      v-if="active"
      :visible="batchReplaceVisible"
      :columns="active.columns"
      :initial-column="active.selected?.column ?? null"
      :busy="busy"
      :error="batchReplaceError"
      @submit="submitBatchReplace"
      @close="batchReplaceVisible = false"
    />
    <SettingsDialog
      :visible="settingsVisible"
      :theme="themeMode"
      :locale="currentLocale"
      :zoom="zoom"
      @close="settingsVisible = false"
      @update:theme="setTheme"
      @update:locale="setLocale"
      @update:zoom="setZoom"
    />
    <CellEditor
      v-if="editor && active && selectedColumn"
      :column="selectedColumn"
      :row="editor.row"
      :value="selectedValue"
      :busy="busy"
      :error="editError"
      @apply="applyCell"
      @cancel="editor = null"
    />
    <UnsavedChangesDialog
      :visible="!!confirmation"
      :title="t('parquet.unsavedTitle')"
      :file-name="confirmation ? basename(confirmation.tab.path) : ''"
      :message="
        t(
          confirmation?.reload
            ? 'parquet.unsavedReload'
            : 'parquet.unsavedClose'
        )
      "
      @save="resolveConfirmation('save')"
      @discard="resolveConfirmation('discard')"
      @cancel="resolveConfirmation('cancel')"
    />
    <div v-if="dropping" class="drop-area">{{ t("parquet.drop") }}</div>
    <div
      v-if="showExportMenu"
      class="menu-overlay"
      @click="showExportMenu = false"
    ></div>
  </div>
</template>

<style scoped>
.app {
  --tool-accent: #0f766e;
  height: 100vh;
  display: flex;
  flex-direction: column;
}
:root[data-theme="dark"] .app {
  --tool-accent: #2dd4bf;
}
.toolbar {
  flex: 0 0 auto;
  display: flex;
  align-items: center;
  gap: 2px;
  padding: 5px 10px;
  border-bottom: 1px solid var(--shell-toolbar-border);
  background: var(--shell-toolbar-bg);
  user-select: none;
}
.filename {
  flex: 1 1 auto;
  font-size: 13px;
  color: var(--shell-filename-color);
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
  margin: 0 8px;
  cursor: default;
}
.btn {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  gap: 4px;
  flex: 0 0 auto;
  font-size: 13px;
  padding: 4px 10px;
  border-radius: 6px;
  border: 1px solid var(--border);
  background: var(--bg-btn);
  color: var(--fg);
  cursor: pointer;
}
.btn:hover {
  background: var(--bg-btn-hover);
}
.btn:disabled {
  opacity: 0.5;
  cursor: default;
}
.toolbar .btn.icon {
  width: 30px;
  height: 30px;
  padding: 0;
  border-radius: 5px;
  border-color: transparent;
  background: transparent;
}
.toolbar .btn.lang {
  height: 30px;
  padding: 0 8px;
  border-radius: 5px;
  border-color: transparent;
  background: transparent;
  color: var(--fg-muted);
}
.toolbar .btn:hover:not(:disabled) {
  background: var(--bg-btn-hover);
  color: var(--fg);
}
.toolbar .btn:active:not(:disabled) {
  background: color-mix(in srgb, var(--tool-accent) 14%, transparent);
}
.toolbar .btn:disabled {
  opacity: 0.42;
  filter: saturate(0.2);
}
.toolbar .btn:focus-visible {
  outline: 2px solid var(--tool-accent);
  outline-offset: 1px;
}
.toolbar .btn.icon.active {
  color: var(--tool-accent);
  background: color-mix(in srgb, var(--tool-accent) 12%, transparent);
  border-color: color-mix(in srgb, var(--tool-accent) 28%, transparent);
}
.export-wrap {
  position: relative;
  flex: 0 0 auto;
}
.export-menu {
  position: absolute;
  top: 100%;
  right: 0;
  margin-top: 4px;
  background: var(--shell-export-bg);
  border: 1px solid var(--border);
  border-radius: 8px;
  box-shadow: 0 8px 24px rgba(0, 0, 0, 0.18);
  min-width: 220px;
  padding: 4px;
  z-index: 30;
}
.menu-item {
  display: flex;
  flex-direction: column;
  align-items: flex-start;
  gap: 2px;
  width: 100%;
  padding: 8px 12px;
  background: transparent;
  border: none;
  border-radius: 6px;
  color: var(--fg);
  cursor: pointer;
  text-align: left;
  font: inherit;
}
.menu-item:hover:not(:disabled) {
  background: var(--shell-export-hover-bg);
}
.menu-item:disabled {
  opacity: 0.45;
  cursor: not-allowed;
}
.mi-label {
  font-size: 13px;
  font-weight: 500;
}
.menu-overlay {
  position: fixed;
  inset: 0;
  z-index: 20;
}
.zoom-tools {
  display: inline-flex;
  align-items: center;
  gap: 2px;
  margin-inline: 3px;
}
.zoom-step {
  width: 27px !important;
  height: 27px !important;
}
.zoom-label {
  min-width: 42px;
  height: 27px;
  padding: 0 5px;
  font-size: 12px;
  font-variant-numeric: tabular-nums;
  border-radius: 5px;
  border-color: transparent;
  background: transparent;
}
@media (max-width: 760px) {
  .zoom-step {
    display: none !important;
  }
}
@media (max-width: 640px) {
  .toolbar {
    gap: 3px;
    padding-inline: 8px;
  }
  .filename {
    margin-inline: 4px;
  }
}

.statusbar {
  flex: 0 0 auto;
  display: flex;
  align-items: center;
  gap: 6px;
  padding: 3px 12px;
  border-top: 1px solid var(--shell-toolbar-border);
  background: var(--shell-toolbar-bg);
  font-size: 11.5px;
  color: var(--shell-filename-color);
  font-variant-numeric: tabular-nums;
  user-select: none;
}
.sb-dot {
  opacity: 0.45;
}
.layout {
  flex: 1 1 auto;
  display: flex;
  min-height: 0;
}
.left,
.right {
  flex: 0 0 auto;
  background: var(--shell-sidebar-bg);
  border-right: 1px solid var(--shell-sidebar-border);
  display: flex;
  flex-direction: column;
  min-width: 160px;
  overflow: hidden;
}
.right {
  background: var(--shell-right-bg);
  border-right: none;
  border-left: 1px solid var(--shell-sidebar-border);
}
.panel-header {
  display: flex;
  justify-content: space-between;
  align-items: center;
  padding: 8px 12px;
  font-size: 12px;
  text-transform: uppercase;
  letter-spacing: 0.6px;
  color: var(--shell-panel-header-color);
  border-bottom: 1px solid var(--shell-panel-header-border);
}
.panel-error {
  padding: 8px 12px;
  font-size: 12px;
  color: #c00;
  background: rgba(255, 0, 0, 0.06);
}
.tree-scroll {
  flex: 1 1 auto;
  overflow: auto;
}
.empty-tip {
  padding: 16px 12px;
  font-size: 12px;
  color: var(--fg-muted);
  line-height: 1.7;
  white-space: pre-line;
}
.muted {
  color: var(--fg-muted);
}
.resizer {
  flex: 0 0 4px;
  cursor: col-resize;
  background: transparent;
  position: relative;
}
.resizer:hover {
  background: var(--link);
  opacity: 0.4;
}
.viewer {
  flex: 1 1 auto;
  overflow: auto;
  background: var(--reader-bg, var(--bg));
  min-width: 0;
  position: relative;
}

.empty {
  height: 100%;
  display: flex;
  flex-direction: column;
  align-items: center;
  justify-content: center;
  gap: 12px;
  color: var(--fg-muted);
}
.empty-title {
  font-size: 28px;
  font-weight: 600;
}
.empty-hint {
  font-size: 14px;
  line-height: 1.7;
  text-align: center;
  white-space: pre-line;
}
.shortcut-hint {
  font-size: 12px;
  color: var(--fg-muted);
  margin-top: 8px;
}
.recent-files {
  margin-top: 16px;
  width: 360px;
  max-width: 90%;
  display: flex;
  flex-direction: column;
  gap: 2px;
}
.recent-title {
  font-size: 12px;
  color: var(--fg-muted);
  margin-bottom: 4px;
  text-transform: uppercase;
  letter-spacing: 0.04em;
}
.recent-item {
  display: flex;
  flex-direction: column;
  padding: 6px 10px;
  border-radius: 6px;
  cursor: pointer;
  transition: background 0.1s;
}
.recent-item:hover {
  background: var(--bg-active);
}
.recent-name {
  font-size: 13px;
  color: var(--fg);
}
.recent-path {
  font-size: 11px;
  color: var(--fg-muted);
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}
.recent-clear {
  align-self: flex-start;
  margin-top: 6px;
  padding: 4px 10px;
  font-size: 12px;
  color: var(--fg-muted);
  background: transparent;
  border: 1px solid var(--border);
  border-radius: 4px;
  cursor: pointer;
}
.recent-clear:hover {
  color: var(--fg);
  background: var(--bg-btn-hover);
}
.panel-tabs {
  display: flex;
  border-bottom: 1px solid var(--shell-sidebar-border);
  background: var(--shell-sidebar-bg);
}
.tab {
  flex: 1;
  padding: 6px 0;
  font-size: 12px;
  background: transparent;
  color: var(--shell-tab-color);
  border: none;
  border-bottom: 2px solid transparent;
  cursor: pointer;
}
.tab:hover {
  color: var(--shell-tab-hover-color);
}
.tab.active {
  color: var(--shell-tab-active-color);
  border-bottom-color: var(--shell-tab-active-border);
}
.panel-body {
  flex: 1 1 auto;
  display: flex;
  flex-direction: column;
  min-height: 0;
  overflow: hidden;
}

.viewer {
  display: flex;
  flex-direction: column;
  overflow: hidden;
}
.viewer :deep(.grid-scroll) {
  min-height: 0;
}
.panel-header span {
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}
.recent-item {
  border: 0;
  background: transparent;
  text-align: left;
}
.field-row {
  display: flex;
  align-items: baseline;
  gap: 8px;
  justify-content: space-between;
  width: 100%;
  padding: 6px 10px 6px 12px;
  border: 0;
  background: transparent;
  color: var(--fg);
  text-align: left;
  font: inherit;
  font-size: 12px;
  cursor: pointer;
}
.field-row:hover {
  background: var(--tree-row-hover-bg);
}
.field-row.chosen {
  background: var(--tree-row-active-bg);
  color: var(--tree-row-active-color);
}
.field-row span,
.field-row small {
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
}
.field-row small {
  max-width: 52%;
  font-size: 10.5px;
  color: var(--fg-muted);
}
.inspector {
  min-height: 0;
  padding: 12px;
  overflow: auto;
  font-size: 12px;
}
.cell-address,
.cell-type {
  color: var(--fg-muted);
}
.cell-field {
  margin: 5px 0;
  font-size: 14px;
  font-weight: 600;
  overflow-wrap: anywhere;
}
.cell-type {
  overflow-wrap: anywhere;
}
.cell-value {
  margin: 12px 0;
  padding: 8px;
  min-height: 22px;
  font: inherit;
  line-height: 1.5;
  white-space: pre-wrap;
  overflow-wrap: anywhere;
  border: 1px solid var(--border);
  border-radius: 6px;
  background: var(--bg);
}
.inspector-actions {
  display: flex;
  flex-wrap: wrap;
  gap: 6px;
  margin-bottom: 10px;
}
.action-btn {
  padding: 4px 8px;
  font-size: 12px;
  gap: 4px;
}
.pagination {
  margin-left: auto;
  display: flex;
  align-items: center;
  gap: 5px;
  white-space: nowrap;
}
.pagination input {
  padding: 2px 3px;
  width: 5em;
  text-align: center;
  font: inherit;
  color: var(--fg);
  background: var(--bg);
  border: 1px solid var(--border);
  border-radius: 4px;
}
.page-btn {
  padding: 0;
  width: 22px;
  height: 20px;
}
.range {
  margin-right: 4px;
}
.status-message {
  min-width: 0;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}
.error {
  display: flex;
  align-items: center;
  justify-content: space-between;
  flex: 0 0 auto;
  padding: 6px 10px;
  gap: 8px;
  font-size: 13px;
  color: var(--mdr-danger);
  background: var(--bg-toolbar);
  border-bottom: 1px solid var(--border);
  overflow-wrap: anywhere;
}
.drop-area {
  position: fixed;
  inset: 46px 8px 30px;
  z-index: 150;
  display: grid;
  place-items: center;
  background: var(--bg);
  color: var(--link);
  border: 2px dashed var(--link);
  border-radius: 6px;
  font-size: 15px;
  pointer-events: none;
}
@media (max-width: 760px) {
  .left,
  .right {
    max-width: 25%;
    min-width: 0;
  }
  .range,
  .status-message {
    display: none;
  }
}
</style>
