<script setup lang="ts">
import { computed, ref, watch } from "vue";
import { useI18n } from "vue-i18n";
import { useModalDialog } from "../composables/useModalDialog";
import type { Column } from "../parquet";

const props = defineProps<{
  visible: boolean;
  columns: Column[];
  initialColumn: number | null;
  busy: boolean;
  error: string;
}>();
const emit = defineEmits<{
  submit: [
    payload: {
      find: string;
      replace: string;
      column: number | null;
      caseSensitive: boolean;
      wholeCell: boolean;
    },
  ];
  close: [];
}>();
const { t } = useI18n();
const dialog = useModalDialog(() => props.visible);
const findText = ref("");
const replaceText = ref("");
const targetColumn = ref<string>("all");
const caseSensitive = ref(false);
const wholeCell = ref(false);

const editableColumns = computed(() =>
  props.columns
    .map((column, index) => ({ column, index }))
    .filter((item) => item.column.editable)
);

watch(
  () => props.visible,
  (visible) => {
    if (!visible) return;
    const preset = props.initialColumn;
    if (preset !== null && props.columns[preset]?.editable) {
      targetColumn.value = String(preset);
    } else {
      targetColumn.value = "all";
    }
  }
);

function onSubmit() {
  if (!findText.value) return;
  emit("submit", {
    find: findText.value,
    replace: replaceText.value,
    column: targetColumn.value === "all" ? null : Number(targetColumn.value),
    caseSensitive: caseSensitive.value,
    wholeCell: wholeCell.value,
  });
}
</script>

<template>
  <dialog
    ref="dialog"
    class="dialog"
    aria-labelledby="batch-replace-title"
    @cancel.prevent="!busy && emit('close')"
    @click.self="!busy && emit('close')"
  >
    <form class="dialog-frame" @submit.prevent="onSubmit">
      <header class="heading">
        <div id="batch-replace-title" class="title">
          {{ t("parquet.batchReplace") }}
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
      <p class="intro">{{ t("parquet.batchReplaceHint") }}</p>
      <div class="field">
        <label>{{ t("parquet.replaceScope") }}</label>
        <select v-model="targetColumn" :disabled="busy">
          <option value="all">{{ t("parquet.allTextColumns") }}</option>
          <option
            v-for="item in editableColumns"
            :key="item.index"
            :value="String(item.index)"
          >
            {{ item.column.name }} ({{ item.column.dtype }})
          </option>
        </select>
      </div>
      <div class="field">
        <label>{{ t("parquet.findLabel") }}</label>
        <input v-model="findText" :disabled="busy" spellcheck="false" autofocus />
      </div>
      <div class="field">
        <label>{{ t("parquet.replaceLabel") }}</label>
        <input v-model="replaceText" :disabled="busy" spellcheck="false" />
      </div>
      <div class="options">
        <label class="opt">
          <input v-model="caseSensitive" type="checkbox" :disabled="busy" />
          {{ t("parquet.caseSensitive") }}
        </label>
        <label class="opt">
          <input v-model="wholeCell" type="checkbox" :disabled="busy" />
          {{ t("parquet.wholeCell") }}
        </label>
      </div>
      <div v-if="error" class="error" role="alert">{{ error }}</div>
      <div class="actions">
        <button type="button" :disabled="busy" @click="emit('close')">
          {{ t("editor.cancel") }}
        </button>
        <button
          type="submit"
          class="primary"
          :disabled="busy || !findText"
        >
          {{ t("parquet.replaceAll") }}
        </button>
      </div>
    </form>
  </dialog>
</template>

<style scoped>
.dialog {
  width: min(460px, calc(100vw - 36px));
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
.field {
  display: grid;
  gap: 5px;
  margin-bottom: 10px;
}
.field label {
  font-size: 12.5px;
  color: var(--fg-muted);
}
input:not([type="checkbox"]),
select {
  width: 100%;
  box-sizing: border-box;
  padding: 6px 9px;
  font: inherit;
  font-size: 13px;
  color: var(--fg);
  background: var(--bg);
  border: 1px solid var(--border);
  border-radius: 6px;
}
input:focus-visible,
select:focus-visible {
  outline: 1px solid var(--tool-accent, var(--link));
}
.options {
  display: flex;
  gap: 16px;
  margin: 8px 0 4px;
}
.opt {
  display: inline-flex;
  align-items: center;
  gap: 5px;
  font-size: 12.5px;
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
