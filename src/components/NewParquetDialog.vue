<script setup lang="ts">
import { ref } from "vue";
import { useI18n } from "vue-i18n";
import { useModalDialog } from "../composables/useModalDialog";

export interface NewColumnDefinition {
  name: string;
  dtype: "string" | "int32" | "int64" | "float64" | "bool" | "date";
  nullable: boolean;
}
const props = defineProps<{ visible: boolean; busy: boolean; error: string }>();
const emit = defineEmits<{
  create: [columns: NewColumnDefinition[]];
  close: [];
}>();
const { t } = useI18n();
const dialog = useModalDialog(() => props.visible);
const columns = ref<NewColumnDefinition[]>([
  { name: "column_1", dtype: "string", nullable: true },
]);

function addColumn() {
  columns.value.push({
    name: `column_${columns.value.length + 1}`,
    dtype: "string",
    nullable: true,
  });
}
function removeColumn(index: number) {
  if (columns.value.length > 1) columns.value.splice(index, 1);
}
function submit() {
  emit(
    "create",
    columns.value.map((column) => ({ ...column }))
  );
}
</script>

<template>
  <dialog
    ref="dialog"
    class="dialog"
    aria-labelledby="new-parquet-title"
    @cancel.prevent="!busy && emit('close')"
    @click.self="!busy && emit('close')"
  >
    <form class="dialog-frame" @submit.prevent="submit">
      <header class="heading">
        <div id="new-parquet-title" class="title">
          {{ t("parquet.newTable") }}
        </div>
        <button
          type="button"
          class="icon-close"
          :aria-label="t('parquet.closeDialog')"
          :disabled="busy"
          @click="emit('close')"
        >
          ×
        </button>
      </header>
      <p class="intro">{{ t("parquet.newTableHint") }}</p>
      <div class="columns" :aria-label="t('parquet.columnsEditor')">
        <div v-for="(column, index) in columns" :key="index" class="column-row">
          <input
            v-model="column.name"
            required
            maxlength="200"
            :aria-label="t('parquet.columnName')"
            :placeholder="t('parquet.columnName')"
            :disabled="busy"
          />
          <select
            v-model="column.dtype"
            :aria-label="t('parquet.columnType')"
            :disabled="busy"
          >
            <option value="string">{{ t("parquet.types.string") }}</option>
            <option value="int32">{{ t("parquet.types.int32") }}</option>
            <option value="int64">{{ t("parquet.types.int64") }}</option>
            <option value="float64">{{ t("parquet.types.float64") }}</option>
            <option value="bool">{{ t("parquet.types.bool") }}</option>
            <option value="date">{{ t("parquet.types.date") }}</option>
          </select>
          <label class="nullable"
          ><input
            v-model="column.nullable"
            type="checkbox"
            :disabled="busy"
          />{{ t("parquet.nullable") }}</label
          >
          <button
            type="button"
            class="remove"
            :aria-label="t('parquet.removeColumn')"
            :disabled="busy || columns.length === 1"
            @click="removeColumn(index)"
          >
            ×
          </button>
        </div>
      </div>
      <button
        type="button"
        class="add"
        :disabled="busy || columns.length >= 64"
        @click="addColumn"
      >
        + {{ t("parquet.addColumn") }}
      </button>
      <div v-if="error" class="error" role="alert">{{ error }}</div>
      <footer class="actions">
        <button type="button" :disabled="busy" @click="emit('close')">
          {{ t("editor.cancel") }}
        </button>
        <button
          type="submit"
          class="primary"
          :disabled="busy || !columns.length"
        >
          {{ t("parquet.createTable") }}
        </button>
      </footer>
    </form>
  </dialog>
</template>

<style scoped>
.dialog {
  width: min(760px, calc(100vw - 36px));
  padding: 0;
  background: var(--bg);
  color: var(--fg);
  border: 1px solid var(--border);
  border-radius: 10px;
  box-shadow: 0 20px 60px rgb(0 0 0 / 35%);
}
.dialog::backdrop {
  background: rgb(0 0 0 / 42%);
}
.dialog-frame {
  padding: 22px 24px 18px;
}
.heading,
.actions {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 10px;
}
.title {
  font-size: 16px;
  font-weight: 600;
}
.icon-close {
  width: 28px;
  height: 28px;
  font-size: 18px;
}
.intro {
  margin: 10px 0 16px;
  font-size: 13px;
  color: var(--fg-muted);
}
.columns {
  display: grid;
  gap: 8px;
  max-height: min(48vh, 360px);
  overflow: auto;
}
.column-row {
  display: grid;
  grid-template-columns: minmax(120px, 1fr) 140px auto 30px;
  align-items: center;
  gap: 8px;
}
input:not([type="checkbox"]),
select {
  width: 100%;
  min-width: 0;
  box-sizing: border-box;
  padding: 6px 8px;
  font: inherit;
  font-size: 13px;
  color: var(--fg);
  background: var(--bg);
  border: 1px solid var(--border);
  border-radius: 6px;
}
.nullable {
  display: flex;
  align-items: center;
  gap: 5px;
  font-size: 12px;
  white-space: nowrap;
}
.add {
  margin-top: 10px;
}
button {
  font: inherit;
  font-size: 13px;
  padding: 6px 12px;
  border: 1px solid var(--border);
  border-radius: 6px;
  background: var(--bg-btn);
  color: var(--fg);
  cursor: pointer;
}
button:hover {
  background: var(--bg-btn-hover);
}
button:disabled {
  opacity: 0.5;
  cursor: default;
}
.remove {
  width: 28px;
  padding-inline: 0;
  color: var(--fg-muted);
}
.actions {
  justify-content: flex-end;
  margin-top: 16px;
}
.primary,
.primary:hover {
  background: var(--link);
  border-color: var(--link);
  color: var(--bg);
}
.error {
  color: var(--mdr-danger);
  font-size: 13px;
  margin-top: 10px;
}
@media (max-width: 620px) {
  .dialog-frame {
    padding: 18px;
  }
  .column-row {
    grid-template-columns: 1fr 30px;
  }
  .column-row select {
    grid-column: 1;
  }
  .nullable {
    grid-column: 1;
  }
  .remove {
    grid-column: 2;
    grid-row: 1;
  }
}
</style>
