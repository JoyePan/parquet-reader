<script setup lang="ts">
import { ref, watch } from "vue";
import { useI18n } from "vue-i18n";
import { useModalDialog } from "../composables/useModalDialog";
import type { CellValue, Column } from "../parquet";

const props = defineProps<{
  visible: boolean;
  columns: Column[];
  busy: boolean;
  error: string;
}>();
const emit = defineEmits<{
  submit: [values: CellValue[]];
  close: [];
}>();
const { t } = useI18n();
const dialog = useModalDialog(() => props.visible);
const values = ref<string[]>([]);
const nulls = ref<boolean[]>([]);

watch(
  () => [props.visible, props.columns] as const,
  ([visible, columns]) => {
    if (!visible) return;
    values.value = columns.map(() => "");
    nulls.value = columns.map((col) => !col.editable && col.nullable);
  },
  { immediate: true }
);

function onSubmit() {
  emit(
    "submit",
    props.columns.map((col, idx) =>
      nulls.value[idx] || (!col.editable && col.nullable)
        ? null
        : values.value[idx]
    )
  );
}
</script>

<template>
  <dialog
    ref="dialog"
    class="dialog"
    aria-labelledby="add-row-title"
    @cancel.prevent="!busy && emit('close')"
    @click.self="!busy && emit('close')"
  >
    <form class="dialog-frame" @submit.prevent="onSubmit">
      <header class="heading">
        <div id="add-row-title" class="title">{{ t("parquet.addRow") }}</div>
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
      <p class="intro">{{ t("parquet.addRowHint") }}</p>
      <div class="fields">
        <div
          v-for="(col, idx) in columns"
          :key="idx"
          class="field-row"
        >
          <div class="field-meta">
            <span class="field-name">{{ col.name }}</span>
            <span class="field-type">{{ col.dtype }}</span>
          </div>
          <input
            v-model="values[idx]"
            :disabled="busy || nulls[idx] || !col.editable"
            :placeholder="
              !col.editable
                ? t('parquet.readOnlyType')
                : nulls[idx]
                  ? 'NULL'
                  : ''
            "
            spellcheck="false"
          />
          <label v-if="col.nullable" class="null-check">
            <input
              v-model="nulls[idx]"
              type="checkbox"
              :disabled="busy || !col.editable"
            />
            NULL
          </label>
          <span v-else class="req-tag">{{ t("parquet.required") }}</span>
        </div>
      </div>
      <div v-if="error" class="error" role="alert">{{ error }}</div>
      <div class="actions">
        <button type="button" :disabled="busy" @click="emit('close')">
          {{ t("editor.cancel") }}
        </button>
        <button type="submit" class="primary" :disabled="busy">
          {{ t("parquet.addRowSubmit") }}
        </button>
      </div>
    </form>
  </dialog>
</template>

<style scoped>
.dialog {
  width: min(620px, calc(100vw - 36px));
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
  padding: 20px 22px 16px;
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
  padding: 0;
  font-size: 18px;
}
.intro {
  margin: 8px 0 14px;
  font-size: 12.5px;
  color: var(--fg-muted);
}
.fields {
  display: grid;
  gap: 8px;
  max-height: min(52vh, 380px);
  overflow: auto;
  padding-right: 4px;
}
.field-row {
  display: grid;
  grid-template-columns: minmax(110px, 160px) minmax(0, 1fr) 64px;
  align-items: center;
  gap: 8px;
}
.field-meta {
  display: flex;
  flex-direction: column;
  min-width: 0;
}
.field-name {
  font-size: 12.5px;
  font-weight: 500;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}
.field-type {
  font-size: 10.5px;
  color: var(--fg-muted);
}
input:not([type="checkbox"]) {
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
input:focus-visible {
  outline: 1px solid var(--tool-accent, var(--link));
}
.null-check {
  display: inline-flex;
  align-items: center;
  gap: 4px;
  font-size: 11.5px;
  color: var(--fg-muted);
  white-space: nowrap;
}
.req-tag {
  font-size: 11px;
  color: var(--fg-muted);
  text-align: center;
}
.error {
  margin-top: 10px;
  font-size: 12.5px;
  color: var(--mdr-danger);
}
.actions {
  justify-content: flex-end;
  margin-top: 16px;
}
button {
  font: inherit;
  font-size: 13px;
  padding: 6px 14px;
  border: 1px solid var(--border);
  border-radius: 6px;
  background: var(--bg-btn);
  color: var(--fg);
  cursor: pointer;
}
button:hover:not(:disabled) {
  background: var(--bg-btn-hover);
}
button:disabled {
  opacity: 0.45;
  cursor: default;
}
.primary,
.primary:hover:not(:disabled) {
  background: var(--tool-accent, var(--link));
  border-color: var(--tool-accent, var(--link));
  color: var(--bg);
}
</style>
