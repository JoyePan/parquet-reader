<script setup lang="ts">
import { computed, onMounted, ref } from "vue";
import { getVersion } from "@tauri-apps/api/app";
import { invoke } from "@tauri-apps/api/core";
import { useI18n } from "vue-i18n";
import { useModalDialog } from "../composables/useModalDialog";
import type { AppLocale } from "../i18n";
import type { ThemeMode } from "../composables/useTheme";
import ToolIcon from "./ToolIcon.vue";

const props = defineProps<{
  visible: boolean;
  theme: ThemeMode;
  locale: AppLocale;
  zoom: number;
}>();
const emit = defineEmits<{
  close: [];
  "update:theme": [value: ThemeMode];
  "update:locale": [value: AppLocale];
  "update:zoom": [value: number];
}>();

const { t } = useI18n();
const dialog = useModalDialog(() => props.visible);
const page = ref<"general" | "about">("general");
const currentVersion = ref("");
const backdropPressed = ref(false);
const associationBusy = ref(false);
const associationStatus = ref<"" | "success" | "error">("");
const associationMessage = ref("");

async function registerAssociations() {
  associationBusy.value = true;
  associationStatus.value = "";
  associationMessage.value = "";
  try {
    await invoke("register_file_associations");
    associationStatus.value = "success";
    associationMessage.value = t("parquet.associationSuccess");
  } catch (reason) {
    associationStatus.value = "error";
    const msg = reason instanceof Error ? reason.message : String(reason);
    associationMessage.value = `${t("parquet.associationFailed")}: ${msg}`;
  } finally {
    associationBusy.value = false;
  }
}

const zoomPercent = computed(() => Math.round(props.zoom * 100));
const zoomSlider = computed({
  get: () => zoomPercent.value,
  set: (value: number) => emit("update:zoom", value / 100),
});

const pages = [
  { id: "general", icon: "settings", label: "parquet.general" },
  { id: "about", icon: "outline", label: "parquet.about" },
] as const;

const shortcutItems = [
  { label: "parquet.shortcutsSave", keys: "Ctrl+S / Ctrl+Shift+S" },
  { label: "parquet.shortcutsUndo", keys: "Ctrl+Z / Ctrl+Y" },
  { label: "parquet.shortcutsCell", keys: "F2 / Ctrl+C / Ctrl+V" },
  { label: "parquet.shortcutsNull", keys: "Delete" },
  { label: "parquet.shortcutsNav", keys: "Tab / Home / End" },
] as const;

onMounted(async () => {
  try {
    currentVersion.value = await getVersion();
  } catch {
    currentVersion.value = "";
  }
});
</script>

<template>
  <dialog
    ref="dialog"
    class="settings-dialog"
    aria-labelledby="settings-title"
    @cancel.prevent="emit('close')"
    @pointerdown="backdropPressed = $event.target === dialog"
    @click.self="backdropPressed && emit('close')"
  >
    <div class="settings-frame">
      <header class="settings-header">
        <h1 id="settings-title">{{ t("parquet.settings") }}</h1>
        <button
          type="button"
          class="close-button"
          :aria-label="t('parquet.closeDialog')"
          @click="emit('close')"
        >
          <span aria-hidden="true">×</span>
        </button>
      </header>

      <div class="settings-layout">
        <nav class="settings-nav" :aria-label="t('parquet.settings')">
          <button
            v-for="item in pages"
            :key="item.id"
            type="button"
            class="nav-item"
            :aria-current="page === item.id ? 'page' : undefined"
            @click="page = item.id"
          >
            <ToolIcon :name="item.icon" />
            {{ t(item.label) }}
          </button>
        </nav>

        <div class="settings-content">
          <h2 class="page-title">
            {{ t(page === "general" ? "parquet.general" : "parquet.about") }}
          </h2>

          <template v-if="page === 'general'">
            <section class="setting-section">
              <h3>{{ t("parquet.appearance") }}</h3>
              <div class="setting-list">
                <div class="setting-row">
                  <label for="pq-theme">{{ t("parquet.themeLabel") }}</label>
                  <select
                    id="pq-theme"
                    class="setting-control"
                    :value="theme"
                    @change="
                      emit(
                        'update:theme',
                        ($event.target as HTMLSelectElement).value as ThemeMode
                      )
                    "
                  >
                    <option value="system">
                      {{ t("parquet.theme.system") }}
                    </option>
                    <option value="light">
                      {{ t("parquet.theme.light") }}
                    </option>
                    <option value="dark">{{ t("parquet.theme.dark") }}</option>
                  </select>
                </div>

                <div class="setting-row">
                  <label for="pq-locale">{{ t("parquet.language") }}</label>
                  <select
                    id="pq-locale"
                    class="setting-control"
                    :value="locale"
                    @change="
                      emit(
                        'update:locale',
                        ($event.target as HTMLSelectElement).value as AppLocale
                      )
                    "
                  >
                    <option value="zh-CN">简体中文</option>
                    <option value="en-US">English</option>
                  </select>
                </div>

                <div class="setting-row">
                  <label for="pq-zoom">{{ t("parquet.zoom") }}</label>
                  <div class="setting-control range-control">
                    <button
                      type="button"
                      class="step-button"
                      :aria-label="t('parquet.zoomOut')"
                      @click="
                        emit(
                          'update:zoom',
                          Math.max(0.7, Math.round((zoom - 0.1) * 10) / 10)
                        )
                      "
                    >
                      −
                    </button>
                    <input
                      id="pq-zoom"
                      v-model.number="zoomSlider"
                      type="range"
                      min="70"
                      max="150"
                      step="10"
                      :aria-label="t('parquet.zoom')"
                    />
                    <button
                      type="button"
                      class="step-button"
                      :aria-label="t('parquet.zoomIn')"
                      @click="
                        emit(
                          'update:zoom',
                          Math.min(1.5, Math.round((zoom + 0.1) * 10) / 10)
                        )
                      "
                    >
                      +
                    </button>
                    <button
                      type="button"
                      class="control-value reset-button"
                      :title="t('parquet.zoomReset')"
                      @click="emit('update:zoom', 1)"
                    >
                      {{ zoomPercent }}%
                    </button>
                  </div>
                </div>
              </div>
            </section>

            <section class="setting-section">
              <h3>{{ t("parquet.fileAssociation") }}</h3>
              <div class="setting-list">
                <div class="setting-row action-row">
                  <div>
                    <p class="setting-hint">
                      {{ t("parquet.fileAssociationHint") }}
                    </p>
                    <p
                      v-if="associationMessage"
                      role="status"
                      class="status-message"
                      :class="associationStatus"
                    >
                      {{ associationMessage }}
                    </p>
                  </div>
                  <button
                    type="button"
                    class="button"
                    :disabled="associationBusy"
                    @click="registerAssociations"
                  >
                    {{
                      t(
                        associationBusy
                          ? "parquet.registering"
                          : "parquet.registerAssociation"
                      )
                    }}
                  </button>
                </div>
              </div>
            </section>
          </template>

          <template v-else>
            <section class="setting-section">
              <h3>PQ Reader</h3>
              <div class="setting-list">
                <div class="setting-row">
                  <span>{{ t("parquet.version") }}</span>
                  <span class="value-muted">
                    {{ currentVersion ? `v${currentVersion}` : "—" }}
                  </span>
                </div>
                <div class="setting-row">
                  <span>License</span>
                  <span class="value-muted">MIT</span>
                </div>
              </div>
            </section>

            <section class="setting-section">
              <h3>{{ t("parquet.shortcutsTitle") }}</h3>
              <div class="setting-list">
                <div
                  v-for="item in shortcutItems"
                  :key="item.keys"
                  class="setting-row"
                >
                  <span>{{ t(item.label) }}</span>
                  <kbd class="shortcut-kbd">{{ item.keys }}</kbd>
                </div>
              </div>
            </section>
          </template>
        </div>
      </div>

      <footer class="settings-footer">
        <button type="button" class="button primary" @click="emit('close')">
          {{ t("parquet.done") }}
        </button>
      </footer>
    </div>
  </dialog>
</template>

<style scoped>
.settings-dialog {
  position: fixed;
  inset: 0;
  margin: auto;
  width: min(680px, calc(100vw - 28px));
  height: min(470px, calc(100vh - 28px));
  max-width: none;
  max-height: none;
  padding: 0;
  overflow: hidden;
  background: var(--bg);
  color: var(--fg);
  border: 1px solid var(--border);
  border-radius: 12px;
  box-shadow: 0 20px 64px rgb(0 0 0 / 26%);
  font-size: 13px;
}

.settings-dialog::backdrop {
  background: rgb(12 18 28 / 42%);
}

.settings-frame {
  display: grid;
  grid-template-rows: auto minmax(0, 1fr) auto;
  height: 100%;
}

.settings-header,
.settings-footer {
  display: flex;
  align-items: center;
  padding: 10px 20px;
  background: var(--bg-toolbar);
}

.settings-header {
  justify-content: space-between;
  border-bottom: 1px solid var(--border);
}

.settings-header h1 {
  margin: 0;
  font-size: 16px;
  font-weight: 650;
}

.settings-footer {
  justify-content: flex-end;
  border-top: 1px solid var(--border);
}

.close-button {
  width: 32px;
  height: 32px;
  padding: 0;
  border: 0;
  border-radius: 6px;
  background: transparent;
  color: var(--fg-muted);
  cursor: pointer;
  font: inherit;
  font-size: 22px;
  line-height: 1;
}

.close-button:hover {
  color: var(--fg);
  background: var(--bg-btn-hover);
}

.settings-layout {
  display: grid;
  grid-template-columns: clamp(120px, 22vw, 164px) minmax(0, 1fr);
  min-height: 0;
}

.settings-nav {
  display: flex;
  flex-direction: column;
  gap: 4px;
  overflow-y: auto;
  padding: 16px 10px;
  background: var(--shell-sidebar-bg);
  border-inline-end: 1px solid var(--border);
}

.nav-item {
  display: flex;
  gap: 9px;
  align-items: center;
  min-height: 36px;
  padding: 6px 10px;
  text-align: start;
  font: inherit;
  background: transparent;
  color: var(--fg);
  border: 1px solid transparent;
  border-radius: 6px;
  cursor: pointer;
}

.nav-item :deep(svg) {
  width: 16px;
  height: 16px;
}

.nav-item:hover {
  background: var(--tree-row-hover-bg);
}

.nav-item[aria-current="page"] {
  color: var(--tool-accent, var(--tree-row-active-color));
  background: color-mix(in srgb, var(--tool-accent, var(--link)) 12%, transparent);
  box-shadow: inset 2px 0 var(--tool-accent, var(--shell-tab-active-border));
  font-weight: 600;
}

.settings-content {
  min-width: 0;
  overflow-y: auto;
  overscroll-behavior: contain;
  scrollbar-gutter: stable;
  padding: 22px 26px 24px;
}

.page-title {
  margin: 0 0 16px;
  font-size: 22px;
  font-weight: 650;
  line-height: 1.25;
}

.setting-section + .setting-section {
  margin-top: 22px;
}

.setting-section > h3 {
  margin: 0 0 8px;
  font-size: 13px;
  line-height: 1.4;
  font-weight: 600;
}

.setting-list {
  border: 1px solid var(--border);
  border-radius: 8px;
}

.setting-list > :not(:first-child) {
  border-top: 1px solid var(--border);
}

.setting-row {
  display: grid;
  grid-template-columns: minmax(0, 1fr) auto;
  align-items: center;
  gap: 12px;
  min-height: 48px;
  padding: 7px 14px;
}

.setting-control {
  width: clamp(145px, 28vw, 224px);
  min-width: 0;
}

select {
  padding: 6px 10px;
  background: var(--bg-btn);
  color: var(--fg);
  border: 1px solid var(--border);
  border-radius: 6px;
  font: inherit;
}

.range-control {
  display: flex;
  align-items: center;
  gap: 6px;
}

.range-control input[type="range"] {
  flex: 1;
  min-width: 60px;
  accent-color: var(--tool-accent, var(--link));
}

.step-button,
.reset-button,
.button {
  font: inherit;
  font-size: 13px;
  padding: 6px 12px;
  border: 1px solid var(--border);
  border-radius: 6px;
  background: var(--bg-btn);
  color: var(--fg);
  cursor: pointer;
}

.step-button {
  width: 28px;
  height: 28px;
  padding: 0;
}

.control-value {
  font-variant-numeric: tabular-nums;
  font-size: 12px;
}

.reset-button {
  min-width: 50px;
  padding: 5px 6px;
}

.step-button:hover,
.reset-button:hover,
.button:hover {
  background: var(--bg-btn-hover);
}

.settings-dialog :is(button, input, select):focus-visible {
  outline: 2px solid var(--tool-accent, var(--link));
  outline-offset: 2px;
}

.button.primary {
  min-width: 84px;
  background: var(--tool-accent, var(--link));
  border-color: var(--tool-accent, var(--link));
  color: var(--bg);
  font-weight: 600;
}

.button.primary:hover {
  background: color-mix(in srgb, var(--tool-accent, var(--link)) 86%, var(--bg));
}

.value-muted {
  color: var(--fg-muted);
  font-variant-numeric: tabular-nums;
}

.shortcut-kbd {
  padding: 2px 6px;
  font-size: 11.5px;
  font-family: ui-monospace, SFMono-Regular, Consolas, monospace;
  color: var(--fg-muted);
  background: var(--bg-toolbar);
  border: 1px solid var(--border);
  border-radius: 4px;
}

.action-row {
  padding-block: 10px;
}

.setting-hint,
.status-message {
  margin: 0;
  font-size: 12px;
  line-height: 1.5;
  color: var(--fg-muted);
  overflow-wrap: anywhere;
}

.status-message {
  margin-top: 4px;
}

.status-message.success {
  color: var(--mdr-success);
}

.status-message.error {
  color: var(--mdr-danger);
}

.button:disabled {
  opacity: 0.6;
  cursor: default;
}

@media (max-width: 520px) {
  .settings-layout {
    grid-template-columns: 1fr;
    grid-template-rows: auto minmax(0, 1fr);
  }
  .settings-nav {
    flex-direction: row;
    border-inline-end: 0;
    border-bottom: 1px solid var(--border);
    padding: 8px 12px;
  }
  .settings-content {
    padding: 16px;
  }
  .setting-row {
    grid-template-columns: 1fr;
    gap: 6px;
  }
  .setting-control {
    width: 100%;
  }
}
</style>
