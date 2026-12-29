<script setup lang="ts">
import { ref } from "vue";
import { useI18n } from "vue-i18n";
import { useModalDialog } from "../composables/useModalDialog";
import type { CellValue, Column } from "../parquet";

const props = defineProps<{
  column: Column;
  row: number;
  value: CellValue;
  error: string;
  busy: boolean;
}>();
const emit = defineEmits<{ apply: [value: CellValue]; cancel: [] }>();
const { t } = useI18n();
const input = ref(props.value ?? "");
const useNull = ref(props.value === null);
const dialog = useModalDialog(() => true);
</script>

<template>
  <dialog
    ref="dialog"
    class="dialog"
    aria-labelledby="cell-editor-title"
    @cancel.prevent="!busy && emit('cancel')"
    @click.self="!busy && emit('cancel')"
  >
    <form
      class="dialog-frame"
      @submit.prevent="emit('apply', useNull ? null : input)"
    >
      <div id="cell-editor-title" class="title">
        {{ t("parquet.editCell") }}
      </div>
      <div class="field">
        {{ t("parquet.rowNumber", { row: row + 1 }) }} · {{ column.name }} ·
        {{ column.dtype }}
      </div>
      <textarea
        v-model="input"
        rows="4"
        autofocus
        :disabled="busy || useNull"
        :aria-label="t('parquet.value')"
        spellcheck="false"
        @keydown.ctrl.enter.prevent="
          !busy && emit('apply', useNull ? null : input)
        "
      />
      <label v-if="column.nullable" class="null-option">
        <input v-model="useNull" type="checkbox" :disabled="busy" />
        {{ t("parquet.setNull") }}
      </label>
      <div v-if="error" class="error" role="alert">{{ error }}</div>
      <div class="actions">
        <button type="button" :disabled="busy" @click="emit('cancel')">
          {{ t("editor.cancel") }}
        </button>
        <button type="submit" class="primary" :disabled="busy">
          {{ t("parquet.apply") }}
        </button>
      </div>
    </form>
  </dialog>
</template>

<style scoped>
.dialog {
  width: min(500px, calc(100vw - 40px));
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
.title {
  font-size: 16px;
  font-weight: 600;
  margin-bottom: 8px;
}
.field {
  margin-bottom: 12px;
  color: var(--fg-muted);
  font-size: 13px;
  overflow-wrap: anywhere;
}
textarea {
  width: 100%;
  box-sizing: border-box;
  padding: 8px;
  resize: vertical;
  font: inherit;
  background: var(--bg);
  color: var(--fg);
  border: 1px solid var(--border);
  border-radius: 6px;
}
textarea:focus-visible {
  outline: 1px solid var(--link);
}
.null-option {
  display: flex;
  align-items: center;
  gap: 5px;
  margin-top: 6px;
  font-size: 13px;
}
.error {
  color: var(--mdr-danger);
  font-size: 13px;
  margin-top: 10px;
}
.actions {
  display: flex;
  justify-content: flex-end;
  gap: 8px;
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
button:hover {
  background: var(--bg-btn-hover);
}
.primary,
.primary:hover {
  background: var(--link);
  color: var(--bg);
  border-color: var(--link);
}
button:disabled {
  opacity: 0.5;
  cursor: default;
}
</style>
