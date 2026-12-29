export type CellValue = string | null;

export interface FileSnapshot {
  path: string;
  stamp: unknown;
}

export interface Column {
  name: string;
  dtype: string;
  nullable: boolean;
  editable: boolean;
}

export interface CellAddress {
  row: number;
  column: number;
}

export interface CellEdit extends CellAddress {
  value: CellValue;
}

export interface EditHistoryEntry extends CellAddress {
  before: CellEdit | undefined;
  after: CellEdit | undefined;
}

export interface Page {
  offset: number;
  rows: CellValue[][];
}

export interface TableInfo {
  file: FileSnapshot;
  columns: Column[];
  rowCount: number;
  rowGroups: number;
  pageSize: number;
  page: Page;
}

export interface TableTab extends TableInfo {
  id: string;
  path: string;
  isDirty: boolean;
  selected: CellAddress | null;
  edits: Map<string, CellEdit>;
  undoStack: EditHistoryEntry[];
  redoStack: EditHistoryEntry[];
}

export function cellKey(row: number, column: number) {
  return `${row}:${column}`;
}

export function visibleCell(
  tab: TableTab,
  row: number,
  column: number
): CellValue {
  const edit = tab.edits.get(cellKey(row, column));
  return edit ? edit.value : tab.page.rows[row - tab.page.offset][column];
}
