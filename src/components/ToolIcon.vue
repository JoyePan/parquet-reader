<script setup lang="ts">
import { toolbarIcons, type ToolIconName } from "../icons/toolbar";

defineProps<{ name: ToolIconName }>();
</script>

<template>
  <svg
    class="tool-icon"
    width="18"
    height="18"
    viewBox="0 0 24 24"
    fill="none"
    stroke="currentColor"
    stroke-width="1.6"
    stroke-linecap="round"
    stroke-linejoin="round"
    aria-hidden="true"
    focusable="false"
  >
    <path
      v-for="(part, idx) in toolbarIcons[name]"
      :key="idx"
      :d="part.d"
      :stroke="'stroke' in part ? part.stroke : undefined"
      :fill="'fill' in part ? part.fill : undefined"
      :fill-opacity="'fillOpacity' in part ? part.fillOpacity : undefined"
      :stroke-width="'strokeWidth' in part ? part.strokeWidth : undefined"
    />
  </svg>
</template>

<style scoped>
.tool-icon {
  display: block;
  flex: none;
}
</style>
