<script setup lang="ts">
import { computed, onBeforeUnmount, onMounted, ref } from 'vue'
import {
  HIGHLIGHTER_COLORS,
  HIGHLIGHTER_SIZE_PRESETS,
  PEN_COLORS,
  PEN_SIZE_PRESETS,
  usePaperInkStore,
} from '@/stores/paperInk'

const ink = usePaperInkStore()
const effectiveTool = computed(() => (ink.stylusEraserActive ? 'eraser' : ink.activeTool))

const penPopoverVisible = ref(false)
const hlPopoverVisible = ref(false)
const eraserPopoverVisible = ref(false)

function closePopovers() {
  penPopoverVisible.value = false
  hlPopoverVisible.value = false
  eraserPopoverVisible.value = false
}

function handleSelectCursor() {
  closePopovers()
  ink.setTool('cursor')
}

function handleClickPen() {
  hlPopoverVisible.value = false
  eraserPopoverVisible.value = false
  if (ink.activeTool === 'pen') {
    penPopoverVisible.value = !penPopoverVisible.value
  } else {
    ink.setTool('pen')
    penPopoverVisible.value = true
  }
}

function handleClickHighlighter() {
  penPopoverVisible.value = false
  eraserPopoverVisible.value = false
  if (ink.activeTool === 'highlighter') {
    hlPopoverVisible.value = !hlPopoverVisible.value
  } else {
    ink.setTool('highlighter')
    hlPopoverVisible.value = true
  }
}

function handleClickEraser() {
  if (!ink.hasStrokes) return
  penPopoverVisible.value = false
  hlPopoverVisible.value = false
  if (ink.activeTool === 'eraser') {
    eraserPopoverVisible.value = !eraserPopoverVisible.value
  } else {
    ink.setTool('eraser')
    eraserPopoverVisible.value = true
  }
}

function handleKeydown(e: KeyboardEvent) {
  const target = e.target as HTMLElement | null
  if (
    target &&
    (target.tagName === 'INPUT' ||
      target.tagName === 'TEXTAREA' ||
      target.isContentEditable)
  ) {
    return
  }

  if (e.key === 'Escape') {
    closePopovers()
    if (ink.activeTool !== 'cursor') {
      ink.setTool('cursor')
    }
    return
  }

  const isMod = e.ctrlKey || e.metaKey
  if (!isMod) return

  if (e.key.toLowerCase() === 'z') {
    if (e.shiftKey) {
      if (ink.canRedo) {
        e.preventDefault()
        ink.redo()
      }
    } else if (ink.canUndo) {
      e.preventDefault()
      ink.undo()
    }
  } else if (e.key.toLowerCase() === 'y' && ink.canRedo) {
    e.preventDefault()
    ink.redo()
  }
}

function handleDocumentPointerDown(e: PointerEvent) {
  if (!penPopoverVisible.value && !hlPopoverVisible.value && !eraserPopoverVisible.value) return
  const target = e.target as HTMLElement | null
  if (!target) return
  if (target.closest('.ink-toolbar-pill') || target.closest('.ink-settings-popover')) return
  closePopovers()
}

onMounted(() => {
  window.addEventListener('keydown', handleKeydown)
  document.addEventListener('pointerdown', handleDocumentPointerDown, true)
})

onBeforeUnmount(() => {
  window.removeEventListener('keydown', handleKeydown)
  document.removeEventListener('pointerdown', handleDocumentPointerDown, true)
})
</script>

<template>
  <div class="ink-toolbar-pill no-print" role="toolbar" aria-label="墨迹批注工具栏">
    <!-- Undo -->
    <el-tooltip content="撤销 (Ctrl+Z)" placement="bottom" :show-after="350">
      <button
        type="button"
        class="ink-tool-btn"
        :disabled="!ink.canUndo"
        aria-label="撤销"
        @click="ink.undo()"
      >
        <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round">
          <path d="M9 14 4 9l5-5" />
          <path d="M4 9h10.5a5.5 5.5 0 0 1 5.5 5.5a5.5 5.5 0 0 1-5.5 5.5H11" />
        </svg>
      </button>
    </el-tooltip>

    <!-- Redo -->
    <el-tooltip content="重做 (Ctrl+Shift+Z)" placement="bottom" :show-after="350">
      <button
        type="button"
        class="ink-tool-btn"
        :disabled="!ink.canRedo"
        aria-label="重做"
        @click="ink.redo()"
      >
        <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round">
          <path d="m15 14 5-5-5-5" />
          <path d="M20 9H9.5A5.5 5.5 0 0 0 4 14.5A5.5 5.5 0 0 0 9.5 20H13" />
        </svg>
      </button>
    </el-tooltip>

    <span class="ink-pill-divider" />

    <!-- Eraser with size popover -->
    <el-popover
      v-model:visible="eraserPopoverVisible"
      placement="bottom"
      :width="210"
      trigger="manual"
      popper-class="ink-settings-popover"
    >
      <template #reference>
        <button
          type="button"
          class="ink-tool-btn"
          :class="{ 'is-active': effectiveTool === 'eraser' }"
          :disabled="!ink.hasStrokes && !ink.stylusEraserActive"
          title="橡皮擦（点击可调整擦除范围）"
          aria-label="橡皮擦"
          @click="handleClickEraser"
        >
          <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round">
            <path d="m7 21-4.3-4.3c-1-1-1-2.5 0-3.4l9.6-9.6c1-1 2.5-1 3.4 0l5.6 5.6c1 1 1 2.5 0 3.4L13 21" />
            <path d="M22 21H7" />
            <path d="m5 11 9 9" />
          </svg>
        </button>
      </template>

      <div class="ink-pop-body">
        <div class="ink-pop-header">
          <span class="ink-pop-title">橡皮擦范围</span>
          <span class="ink-pop-value">{{ Math.round(ink.eraserRadius * 2) }}px</span>
        </div>
        <el-slider
          v-model="ink.eraserRadius"
          :min="6"
          :max="30"
          :step="2"
          size="small"
          :show-tooltip="false"
        />
        <div class="ink-pop-hint">按住拖动即可整笔擦除，支持手写笔尾端橡皮</div>
      </div>
    </el-popover>

    <!-- Pen with color/width/pressure popover -->
    <el-popover
      v-model:visible="penPopoverVisible"
      placement="bottom"
      :width="244"
      trigger="manual"
      popper-class="ink-settings-popover"
    >
      <template #reference>
        <button
          type="button"
          class="ink-tool-btn has-swatch"
          :class="{ 'is-active': effectiveTool === 'pen' }"
          title="钢笔（点击选择颜色、粗细与压感）"
          aria-label="钢笔"
          @click="handleClickPen"
        >
          <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round">
            <path d="M21.174 6.812a1 1 0 0 0-3.986-3.987L3.842 16.174a2 2 0 0 0-.5.83l-1.321 4.352a.5.5 0 0 0 .623.622l4.353-1.32a2 2 0 0 0 .83-.497z" />
            <path d="m15 5 4 4" />
          </svg>
          <span class="swatch-dot" :style="{ backgroundColor: ink.penColor }" />
        </button>
      </template>

      <div class="ink-pop-body">
        <div class="ink-pop-header">
          <span class="ink-pop-title">钢笔颜色</span>
          <span class="ink-pop-value">{{ ink.penSize.toFixed(1) }}px</span>
        </div>
        <div class="ink-swatch-row">
          <button
            v-for="c in PEN_COLORS"
            :key="c.value"
            type="button"
            class="ink-color-chip"
            :class="{ 'is-selected': ink.penColor === c.value }"
            :style="{ backgroundColor: c.value }"
            :title="c.label"
            @click="ink.penColor = c.value"
          />
        </div>

        <div class="ink-pop-header" style="margin-top: 10px">
          <span class="ink-pop-title">笔尖粗细</span>
          <div class="ink-size-presets">
            <button
              v-for="sz in PEN_SIZE_PRESETS"
              :key="sz"
              type="button"
              class="ink-size-dot-btn"
              :class="{ 'is-selected': Math.abs(ink.penSize - sz) < 0.3 }"
              @click="ink.penSize = sz"
            >
              <span
                class="ink-size-dot"
                :style="{
                  width: `${Math.max(4, sz * 1.6)}px`,
                  height: `${Math.max(4, sz * 1.6)}px`,
                  backgroundColor: ink.penColor,
                }"
              />
            </button>
          </div>
        </div>
        <el-slider
          v-model="ink.penSize"
          :min="1.5"
          :max="10"
          :step="0.5"
          size="small"
          :show-tooltip="false"
        />

        <div class="ink-pop-switch-row">
          <span class="ink-pop-title">压感笔锋</span>
          <el-switch v-model="ink.pressureEnabled" size="small" />
        </div>
      </div>
    </el-popover>

    <!-- Pointer / Select Mode (Default) -->
    <el-tooltip content="指针 / 正常阅读作答 (Esc)" placement="bottom" :show-after="350">
      <button
        type="button"
        class="ink-tool-btn"
        :class="{ 'is-active': effectiveTool === 'cursor' }"
        aria-label="指针模式"
        @click="handleSelectCursor"
      >
        <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round">
          <path d="M4.037 4.688a.495.495 0 0 1 .651-.651l16 6.5a.5.5 0 0 1-.063.947l-6.124 1.58a2 2 0 0 0-1.438 1.435l-1.579 6.126a.5.5 0 0 1-.947.063z" />
        </svg>
      </button>
    </el-tooltip>

    <!-- Highlighter with color/width/pressure popover -->
    <el-popover
      v-model:visible="hlPopoverVisible"
      placement="bottom"
      :width="244"
      trigger="manual"
      popper-class="ink-settings-popover"
    >
      <template #reference>
        <button
          type="button"
          class="ink-tool-btn has-swatch"
          :class="{ 'is-active': effectiveTool === 'highlighter' }"
          title="荧光笔（点击选择颜色与宽度）"
          aria-label="荧光笔"
          @click="handleClickHighlighter"
        >
          <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round">
            <path d="m9 11-6 6v3h9l3-3" />
            <path d="m22 12-4.6 4.6a2 2 0 0 1-2.8 0l-5.2-5.2a2 2 0 0 1 0-2.8L14 4" />
          </svg>
          <span class="swatch-dot" :style="{ backgroundColor: ink.highlighterColor }" />
        </button>
      </template>

      <div class="ink-pop-body">
        <div class="ink-pop-header">
          <span class="ink-pop-title">荧光笔颜色</span>
          <span class="ink-pop-value">{{ Math.round(ink.highlighterSize) }}px</span>
        </div>
        <div class="ink-swatch-row">
          <button
            v-for="c in HIGHLIGHTER_COLORS"
            :key="c.value"
            type="button"
            class="ink-color-chip"
            :class="{ 'is-selected': ink.highlighterColor === c.value }"
            :style="{ backgroundColor: c.value }"
            :title="c.label"
            @click="ink.highlighterColor = c.value"
          />
        </div>

        <div class="ink-pop-header" style="margin-top: 10px">
          <span class="ink-pop-title">涂抹宽度</span>
          <div class="ink-size-presets">
            <button
              v-for="sz in HIGHLIGHTER_SIZE_PRESETS"
              :key="sz"
              type="button"
              class="ink-size-dot-btn"
              :class="{ 'is-selected': Math.abs(ink.highlighterSize - sz) < 1 }"
              @click="ink.highlighterSize = sz"
            >
              <span
                class="ink-hl-bar"
                :style="{
                  width: `${Math.round(sz * 0.72)}px`,
                  backgroundColor: ink.highlighterColor,
                }"
              />
            </button>
          </div>
        </div>
        <el-slider
          v-model="ink.highlighterSize"
          :min="10"
          :max="32"
          :step="2"
          size="small"
          :show-tooltip="false"
        />

        <div class="ink-pop-switch-row">
          <span class="ink-pop-title">压感微调</span>
          <el-switch v-model="ink.pressureEnabled" size="small" />
        </div>
      </div>
    </el-popover>

    <span class="ink-pill-divider" />

    <!-- Show/Hide Ink -->
    <el-tooltip
      :content="ink.visible ? '隐藏墨迹' : '显示墨迹'"
      placement="bottom"
      :show-after="350"
    >
      <button
        type="button"
        class="ink-tool-btn"
        :class="{ 'is-muted-active': !ink.visible && ink.hasStrokes }"
        :disabled="!ink.hasStrokes"
        :aria-label="ink.visible ? '隐藏墨迹' : '显示墨迹'"
        @click="ink.toggleVisible()"
      >
        <svg v-if="ink.visible" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round">
          <path d="M2.062 12.348a1 1 0 0 1 0-.696 10.75 10.75 0 0 1 19.876 0 1 1 0 0 1 0 .696 10.75 10.75 0 0 1-19.876 0" />
          <circle cx="12" cy="12" r="3" />
        </svg>
        <svg v-else viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round">
          <path d="M10.733 5.076a10.744 10.744 0 0 1 11.205 6.575 1 1 0 0 1 0 .696 10.747 10.747 0 0 1-1.444 2.49" />
          <path d="M14.084 14.158a3 3 0 0 1-4.242-4.242" />
          <path d="M17.479 17.499a10.75 10.75 0 0 1-15.417-5.151 1 1 0 0 1 0-.696 10.75 10.75 0 0 1 4.446-5.143" />
          <path d="m2 2 20 20" />
        </svg>
      </button>
    </el-tooltip>

    <!-- Clear All -->
    <el-popconfirm
      title="确认清空当前试卷的全部墨迹批注？"
      confirm-button-text="清空"
      cancel-button-text="取消"
      confirm-button-type="danger"
      width="220"
      @confirm="ink.clearAll()"
    >
      <template #reference>
        <span class="ink-popconfirm-wrap">
          <el-tooltip content="清空批注" placement="bottom" :show-after="350">
            <button
              type="button"
              class="ink-tool-btn is-danger"
              :disabled="!ink.hasStrokes"
              aria-label="清空批注"
              @click="closePopovers"
            >
              <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round">
                <path d="M3 6h18" />
                <path d="M19 6v14c0 1-1 2-2 2H7c-1 0-2-1-2-2V6" />
                <path d="M8 6V4c0-1 1-2 2-2h4c1 0 2 1 2 2v2" />
                <line x1="10" x2="10" y1="11" y2="17" />
                <line x1="14" x2="14" y1="11" y2="17" />
              </svg>
            </button>
          </el-tooltip>
        </span>
      </template>
    </el-popconfirm>
  </div>
</template>

<style scoped>
.ink-toolbar-pill {
  display: inline-flex;
  align-items: center;
  gap: 2px;
  height: 34px;
  padding: 2px 3px;
  border-radius: 9px;
  background-color: var(--el-fill-color-light);
  border: 1px solid var(--el-border-color-lighter);
  user-select: none;
  flex-shrink: 0;
}

.ink-pill-divider {
  width: 1px;
  height: 16px;
  margin: 0 2px;
  background-color: var(--el-border-color);
}

.ink-popconfirm-wrap {
  display: inline-flex;
}

.ink-tool-btn {
  position: relative;
  display: inline-flex;
  align-items: center;
  justify-content: center;
  width: 28px;
  height: 28px;
  padding: 0;
  border: 1px solid transparent;
  border-radius: 6px;
  background: transparent;
  color: var(--el-text-color-regular);
  cursor: pointer;
  transition: background-color 0.14s ease, color 0.14s ease, box-shadow 0.14s ease, border-color 0.14s ease, opacity 0.14s ease;
}

.ink-tool-btn svg {
  width: 15px;
  height: 15px;
}

.ink-tool-btn:hover:not(:disabled) {
  background-color: var(--el-fill-color);
  color: var(--el-text-color-primary);
}

.ink-tool-btn.is-active {
  background-color: var(--el-bg-color);
  color: var(--el-color-primary);
  border-color: var(--el-border-color);
  box-shadow: 0 1px 2px rgba(0, 0, 0, 0.08);
}

.ink-tool-btn.is-muted-active {
  color: var(--el-color-warning);
}

.ink-tool-btn.is-danger:hover:not(:disabled) {
  color: var(--el-color-danger);
  background-color: var(--el-color-danger-light-9);
}

.ink-tool-btn:disabled {
  opacity: 0.32;
  cursor: not-allowed;
}

.ink-tool-btn.has-swatch .swatch-dot {
  position: absolute;
  right: 3px;
  bottom: 3px;
  width: 6px;
  height: 6px;
  border-radius: 50%;
  border: 1px solid var(--el-bg-color);
  pointer-events: none;
}

.ink-pop-body {
  padding: 2px 2px 0;
}

.ink-pop-header {
  display: flex;
  align-items: center;
  justify-content: space-between;
  margin-bottom: 6px;
}

.ink-pop-title {
  font-size: 12px;
  font-weight: 600;
  color: var(--el-text-color-primary);
}

.ink-pop-value {
  font-size: 11px;
  font-family: ui-monospace, SFMono-Regular, Menlo, monospace;
  color: var(--el-text-color-secondary);
}

.ink-swatch-row {
  display: flex;
  align-items: center;
  gap: 8px;
}

.ink-color-chip {
  width: 22px;
  height: 22px;
  border-radius: 50%;
  border: 2px solid transparent;
  cursor: pointer;
  padding: 0;
  box-shadow: inset 0 0 0 1px rgba(0, 0, 0, 0.14);
  transition: transform 0.12s ease, box-shadow 0.12s ease;
}

.ink-color-chip:hover {
  transform: scale(1.12);
}

.ink-color-chip.is-selected {
  box-shadow: 0 0 0 2px var(--el-bg-color), 0 0 0 3.5px var(--el-color-primary);
}

.ink-size-presets {
  display: flex;
  align-items: center;
  gap: 4px;
}

.ink-size-dot-btn {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  width: 24px;
  height: 22px;
  padding: 0;
  border-radius: 5px;
  border: 1px solid var(--el-border-color-lighter);
  background: var(--el-fill-color-lighter);
  cursor: pointer;
}

.ink-size-dot-btn.is-selected {
  border-color: var(--el-color-primary);
  background: var(--el-color-primary-light-9);
}

.ink-size-dot {
  border-radius: 50%;
}

.ink-hl-bar {
  height: 6px;
  border-radius: 3px;
}

.ink-pop-switch-row {
  display: flex;
  align-items: center;
  justify-content: space-between;
  margin-top: 6px;
  padding-top: 8px;
  border-top: 1px solid var(--el-border-color-lighter);
}

.ink-pop-hint {
  margin-top: 4px;
  font-size: 11px;
  line-height: 1.45;
  color: var(--el-text-color-secondary);
}
</style>
