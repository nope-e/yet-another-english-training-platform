<script setup lang="ts">
import { ref } from 'vue'
import type { InputNumberInstance } from 'element-plus'
import { useEventListener } from '@vueuse/core'
import {
  DEFAULT_PAPER_ZOOM,
  MAX_PAPER_ZOOM,
  MIN_PAPER_ZOOM,
  STEP_PAPER_ZOOM,
  usePaperZoomStore,
} from '@/stores/paperZoom'

const zoomStore = usePaperZoomStore()
const inputNumberRef = ref<InputNumberInstance>()

function handleZoomChange(val: number | null | undefined) {
  if (typeof val === 'number' && Number.isFinite(val)) {
    zoomStore.setZoom(val)
  }
}

function handleClick(e: MouseEvent) {
  const target = e.target as HTMLElement | null
  if (!target) return
  if (
    target.closest('.el-input-number__decrease') ||
    target.closest('.el-input-number__increase')
  ) {
    return
  }
  if (!zoomStore.isDefaultZoom) {
    zoomStore.resetZoom()
    inputNumberRef.value?.blur()
  }
}

useEventListener(window, 'keydown', (e: KeyboardEvent) => {
  if (!(e.ctrlKey || e.metaKey) || e.altKey) return

  if (e.key === '=' || e.key === '+') {
    e.preventDefault()
    zoomStore.zoomIn()
  } else if (e.key === '-') {
    e.preventDefault()
    zoomStore.zoomOut()
  } else if (e.key === '0') {
    e.preventDefault()
    zoomStore.resetZoom()
  }
})
</script>

<template>
  <el-tooltip
    :content="
      zoomStore.isDefaultZoom
        ? '试卷缩放 50%–200%（快捷键 Ctrl + +/- / 0）'
        : '点击数字重置为 100%（快捷键 Ctrl + 0）'
    "
    placement="bottom"
  >
    <el-input-number
      ref="inputNumberRef"
      :model-value="zoomStore.zoomPercent"
      :min="MIN_PAPER_ZOOM"
      :max="MAX_PAPER_ZOOM"
      :step="STEP_PAPER_ZOOM"
      :value-on-clear="DEFAULT_PAPER_ZOOM"
      size="small"
      class="cet-zoom-input no-print"
      :class="{ 'is-zoomed': !zoomStore.isDefaultZoom }"
      aria-label="试卷缩放比例"
      @update:model-value="handleZoomChange"
      @click="handleClick"
    >
      <template #suffix>
        <span class="cet-zoom-suffix">%</span>
      </template>
    </el-input-number>
  </el-tooltip>
</template>

<style scoped>
.cet-zoom-input {
  width: 112px;
}

.cet-zoom-input.is-zoomed :deep(.el-input__wrapper),
.cet-zoom-input.is-zoomed :deep(.el-input__inner) {
  cursor: pointer;
}

.cet-zoom-input.is-zoomed :deep(.el-input__inner) {
  color: var(--el-color-primary);
  font-weight: 600;
}

.cet-zoom-suffix {
  font-size: 12px;
  color: var(--el-text-color-secondary);
}
</style>
