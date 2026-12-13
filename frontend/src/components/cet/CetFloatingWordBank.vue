<script setup lang="ts">
import { ArrowDown, ArrowUp, Collection } from '@element-plus/icons-vue'

export interface WordBankEntry {
  label: string
  word: string
}

const props = withDefaults(
  defineProps<{
    visible?: boolean
    mode: 'browse' | 'practice' | 'review'
    wordBank: WordBankEntry[]
    activeQuestionNo?: number | string | null
    activeAnswerLabel?: string | null
    answeredCount?: number
    totalCount?: number
    usedLabelMap: Record<string, number[]>
    correctLabelMap: Record<string, number[]>
    showAnswers?: boolean
    collapsed?: boolean
  }>(),
  {
    visible: false,
    activeQuestionNo: null,
    activeAnswerLabel: null,
    answeredCount: 0,
    totalCount: 0,
    showAnswers: false,
    collapsed: false,
  },
)

const emit = defineEmits<{
  (e: 'select', label: string): void
  (e: 'update:collapsed', val: boolean): void
}>()
</script>

<template>
  <Teleport to="body">
    <div v-if="wordBank.length > 0" class="floating-wb-host no-print">
      <Transition name="floating-wb-fade">
        <div v-show="visible" class="floating-wb-wrap">
          <!-- Collapsed Compact Pill -->
          <el-button
            v-if="collapsed"
            type="primary"
            round
            class="collapsed-pill"
            :icon="Collection"
            @click="emit('update:collapsed', false)"
          >
            <span>词库 A–O</span>
            <span v-if="mode === 'practice' && totalCount" class="pill-count">
              {{ answeredCount }}/{{ totalCount }}
            </span>
            <el-icon style="margin-left: 6px"><ArrowUp /></el-icon>
          </el-button>

          <!-- Expanded Compact Floating Card -->
          <el-card
            v-else
            shadow="always"
            class="wb-floating-card"
            body-style="padding: 8px 12px 10px"
          >
            <div class="wb-card-header">
              <div class="wb-card-title">
                <el-icon color="var(--el-color-primary)"><Collection /></el-icon>
                <span class="wb-title-text">词库 A–O</span>
                <template v-if="mode === 'practice'">
                  <el-tag
                    v-if="activeQuestionNo != null"
                    size="small"
                    type="primary"
                    effect="light"
                    class="wb-focus-tag"
                  >
                    第 {{ activeQuestionNo }} 空
                  </el-tag>
                  <span class="wb-hint-text">
                    {{ activeQuestionNo != null ? '点击词卡或按 A–O 键填入' : '点击空白处定位焦点' }}
                  </span>
                </template>
              </div>
              <div class="wb-card-actions">
                <el-tag
                  v-if="mode === 'practice' && totalCount"
                  size="small"
                  :type="answeredCount === totalCount ? 'success' : 'info'"
                  effect="plain"
                  style="font-variant-numeric: tabular-nums"
                >
                  {{ answeredCount }}/{{ totalCount }}
                </el-tag>
                <el-tooltip content="收起词库" placement="top">
                  <el-button
                    circle
                    size="small"
                    text
                    :icon="ArrowDown"
                    @click="emit('update:collapsed', true)"
                  />
                </el-tooltip>
              </div>
            </div>

            <div class="wb-compact-grid">
              <div
                v-for="wb in wordBank"
                :key="wb.label"
                class="wb-chip"
                :class="{
                  'is-clickable': mode === 'practice' || mode === 'browse',
                  'is-selected': mode === 'practice' && activeAnswerLabel === wb.label,
                  'is-used':
                    mode === 'practice' &&
                    Boolean(usedLabelMap[wb.label]?.length) &&
                    activeAnswerLabel !== wb.label,
                  'is-answer':
                    (mode === 'review' || (mode === 'browse' && showAnswers)) &&
                    Boolean(correctLabelMap[wb.label]?.length),
                }"
                :title="
                  mode === 'practice' && activeAnswerLabel === wb.label
                    ? `${wb.label}) ${wb.word}（当前空已选，点击取消）`
                    : mode === 'practice' && usedLabelMap[wb.label]?.length
                      ? `${wb.label}) ${wb.word}（已用于 #${usedLabelMap[wb.label]?.join(',')}，点击将移至当前空）`
                      : `${wb.label}) ${wb.word}`
                "
                @click="emit('select', wb.label)"
              >
                <span class="chip-label">{{ wb.label }}</span>
                <span class="chip-word">{{ wb.word }}</span>
                <span
                  v-if="mode === 'practice' && usedLabelMap[wb.label]?.length"
                  class="chip-badge"
                >
                  #{{ usedLabelMap[wb.label]?.join(',') }}
                </span>
                <span
                  v-else-if="
                    (mode === 'review' || (mode === 'browse' && showAnswers)) &&
                    correctLabelMap[wb.label]?.length
                  "
                  class="chip-badge is-correct"
                >
                  #{{ correctLabelMap[wb.label]?.join(',') }}
                </span>
              </div>
            </div>
          </el-card>
        </div>
      </Transition>
    </div>
  </Teleport>
</template>

<style scoped>
.floating-wb-wrap {
  position: fixed;
  bottom: 18px;
  left: 50%;
  transform: translateX(-50%);
  z-index: 39;
  max-width: min(780px, calc(100vw - 24px));
  width: auto;
  overflow: visible;
}

.floating-wb-fade-enter-active,
.floating-wb-fade-leave-active {
  transition:
    opacity 0.2s ease,
    transform 0.2s ease;
}

.floating-wb-fade-enter-from,
.floating-wb-fade-leave-to {
  opacity: 0;
  transform: translateX(-50%) translateY(14px);
}

.collapsed-pill {
  box-shadow: 0 6px 20px rgba(0, 0, 0, 0.16);
}

.pill-count {
  margin-left: 6px;
  padding: 0 6px;
  border-radius: 999px;
  background-color: rgba(255, 255, 255, 0.22);
  font-size: 12px;
  font-variant-numeric: tabular-nums;
}

.wb-floating-card {
  width: min(780px, calc(100vw - 24px));
  border-radius: 14px;
  border: 1px solid var(--el-border-color-light);
  box-shadow: 0 8px 28px rgba(0, 0, 0, 0.14);
}

.wb-card-header {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 8px;
  margin-bottom: 6px;
}

.wb-card-title {
  display: flex;
  align-items: center;
  gap: 6px;
  min-width: 0;
  flex-wrap: wrap;
}

.wb-title-text {
  font-size: 13px;
  font-weight: 700;
  color: var(--el-text-color-primary);
}

.wb-focus-tag {
  font-weight: 600;
}

.wb-hint-text {
  font-size: 12px;
  color: var(--el-text-color-secondary);
}

.wb-card-actions {
  display: flex;
  align-items: center;
  gap: 4px;
  flex-shrink: 0;
}

.wb-compact-grid {
  display: grid;
  grid-template-columns: repeat(5, minmax(0, 1fr));
  gap: 4px 6px;
}

.wb-chip {
  display: flex;
  align-items: center;
  gap: 4px;
  min-width: 0;
  padding: 3px 7px;
  border-radius: 6px;
  border: 1px solid var(--el-border-color-lighter);
  background-color: var(--el-fill-color-blank);
  font-family: 'Times New Roman', Georgia, serif;
  font-size: 13.5px;
  line-height: 1.35;
  color: var(--el-text-color-primary);
  transition:
    background-color 0.15s,
    border-color 0.15s,
    color 0.15s;
  user-select: none;
}

.wb-chip.is-clickable {
  cursor: pointer;
}

.wb-chip.is-clickable:hover {
  background-color: var(--el-color-primary-light-9);
  border-color: var(--el-color-primary-light-5);
}

.wb-chip.is-selected {
  background-color: var(--el-color-primary-light-8);
  border-color: var(--el-color-primary);
  color: var(--el-color-primary-dark-2);
}

.wb-chip.is-used {
  background-color: var(--el-fill-color-lighter);
  color: var(--el-text-color-placeholder);
}

.wb-chip.is-used .chip-word {
  text-decoration: line-through;
}

.wb-chip.is-answer {
  background-color: var(--el-color-success-light-9);
  border-color: var(--el-color-success-light-5);
}

.chip-label {
  font-weight: 700;
  font-size: 12.5px;
  color: var(--el-color-primary);
  flex-shrink: 0;
  min-width: 14px;
}

.wb-chip.is-used .chip-label {
  color: var(--el-text-color-placeholder);
}

.chip-word {
  flex: 1;
  min-width: 0;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.chip-badge {
  flex-shrink: 0;
  font-family: var(--el-font-family);
  font-size: 11px;
  line-height: 1.2;
  padding: 1px 4px;
  border-radius: 4px;
  background-color: var(--el-fill-color);
  color: var(--el-text-color-secondary);
}

.chip-badge.is-correct {
  background-color: var(--el-color-success-light-8);
  color: var(--el-color-success-dark-2);
}

@media (max-width: 680px) {
  .wb-compact-grid {
    grid-template-columns: repeat(3, minmax(0, 1fr));
  }

  .wb-hint-text {
    display: none;
  }
}

@media (max-width: 460px) {
  .wb-compact-grid {
    grid-template-columns: repeat(2, minmax(0, 1fr));
    max-height: 36vh;
    overflow-y: auto;
  }
}
</style>
