<script setup lang="ts">
import { computed } from 'vue'
import { ArrowDown, ArrowLeft, ArrowRight, ArrowUp, Document } from '@element-plus/icons-vue'
import type { PracticeQuestion } from '@/types'

const props = withDefaults(
  defineProps<{
    visible?: boolean
    mode: 'browse' | 'practice' | 'review'
    questions: PracticeQuestion[]
    currentQuestionId: number | null
    paragraphLabels: string[]
    answers?: Record<number, string>
    showAnswers?: boolean
    collapsed?: boolean
  }>(),
  {
    visible: false,
    showAnswers: false,
    collapsed: false,
  },
)

const emit = defineEmits<{
  (e: 'update:collapsed', val: boolean): void
  (e: 'select-question', questionId: number): void
  (e: 'answer', questionId: number, val: string): void
  (e: 'jump-paragraph', label: string): void
  (e: 'attempt-answer'): void
}>()

const currentIndex = computed(() => {
  if (props.questions.length === 0) return -1
  const idx = props.questions.findIndex((q) => q.id === props.currentQuestionId)
  return idx >= 0 ? idx : 0
})

const currentQuestion = computed<PracticeQuestion | null>(() => {
  if (currentIndex.value < 0) return null
  return props.questions[currentIndex.value] ?? null
})

const currentNo = computed(() => {
  const q = currentQuestion.value
  return q ? (q.display_no ?? q.order_in_group) : null
})

const currentAnswer = computed(() => {
  const q = currentQuestion.value
  if (!q) return ''
  return props.answers?.[q.id] || ''
})

const answeredCount = computed(() => {
  if (!props.answers) return 0
  return props.questions.filter((q) => Boolean(props.answers?.[q.id])).length
})

const hasPrev = computed(() => currentIndex.value > 0)
const hasNext = computed(() => currentIndex.value >= 0 && currentIndex.value < props.questions.length - 1)

function goPrev() {
  if (!hasPrev.value) return
  const prev = props.questions[currentIndex.value - 1]
  if (prev) emit('select-question', prev.id)
}

function goNext() {
  if (!hasNext.value) return
  const next = props.questions[currentIndex.value + 1]
  if (next) emit('select-question', next.id)
}

function handlePickParagraph(label: string) {
  const q = currentQuestion.value
  if (!q) return
  if (props.mode === 'browse') {
    emit('attempt-answer')
    return
  }
  if (props.mode !== 'practice') return
  const nextVal = currentAnswer.value === label ? '' : label
  emit('answer', q.id, nextVal)
}
</script>

<template>
  <Teleport to="body">
    <div v-if="currentQuestion" class="floating-lr-host no-print">
      <Transition name="floating-lr-fade">
        <div v-show="visible" class="floating-lr-wrap">
          <!-- Collapsed Compact Pill -->
          <el-button
            v-if="collapsed"
            type="primary"
            round
            class="collapsed-pill"
            :icon="Document"
            @click="emit('update:collapsed', false)"
          >
            <span>段落匹配 Q{{ currentNo }}</span>
            <span v-if="mode === 'practice' && questions.length" class="pill-count">
              {{ answeredCount }}/{{ questions.length }}
            </span>
            <el-icon style="margin-left: 6px"><ArrowUp /></el-icon>
          </el-button>

          <!-- Expanded Single-Question Floating Card -->
          <el-card
            v-else
            shadow="always"
            class="lr-floating-card"
            body-style="padding: 9px 14px 10px"
          >
            <div class="lr-card-header">
              <div class="lr-card-title">
                <el-icon color="var(--el-color-primary)"><Document /></el-icon>
                <span class="lr-title-text">段落匹配</span>
                <el-tag size="small" type="primary" effect="light" class="lr-q-tag">
                  第 {{ currentNo }} 题 ({{ currentIndex + 1 }}/{{ questions.length }})
                </el-tag>
                <el-button-group size="small" class="lr-nav-group">
                  <el-button :icon="ArrowLeft" :disabled="!hasPrev" @click="goPrev">
                    上一题
                  </el-button>
                  <el-button :disabled="!hasNext" @click="goNext">
                    下一题
                    <el-icon class="el-icon--right"><ArrowRight /></el-icon>
                  </el-button>
                </el-button-group>
              </div>

              <div class="lr-card-actions">
                <el-tag
                  v-if="mode === 'practice'"
                  size="small"
                  :type="answeredCount === questions.length ? 'success' : 'info'"
                  effect="plain"
                  style="font-variant-numeric: tabular-nums"
                >
                  已答 {{ answeredCount }}/{{ questions.length }}
                </el-tag>
                <el-tooltip content="收起题目卡" placement="top">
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

            <!-- Single Statement Stem -->
            <div class="lr-stem-row">
              <span class="lr-stem-no">{{ currentNo }}.</span>
              <span class="lr-stem-text">{{ currentQuestion.stem }}</span>

              <!-- Browse Mode Status -->
              <template v-if="mode === 'browse'">
                <el-space v-if="showAnswers && currentQuestion.correct_answer" :size="4" class="lr-stem-status">
                  <el-tag size="small" type="success" effect="light">
                    答案：{{ currentQuestion.correct_answer }}
                  </el-tag>
                  <el-button
                    size="small"
                    type="primary"
                    link
                    @click="emit('jump-paragraph', currentQuestion.correct_answer!)"
                  >
                    定位 [{{ currentQuestion.correct_answer }}]
                  </el-button>
                </el-space>
                <el-button
                  v-else
                  size="small"
                  plain
                  class="lr-stem-status"
                  @click="emit('attempt-answer')"
                >
                  登录作答
                </el-button>
              </template>

              <!-- Review Mode Status -->
              <el-space v-else-if="mode === 'review'" :size="4" class="lr-stem-status">
                <el-tag size="small" :type="currentQuestion.is_correct ? 'success' : 'danger'">
                  答：{{ currentAnswer || '空' }}
                </el-tag>
                <el-tag size="small" type="success" effect="plain">
                  正：{{ currentQuestion.correct_answer }}
                </el-tag>
                <el-button
                  v-if="currentQuestion.correct_answer"
                  size="small"
                  type="primary"
                  link
                  @click="emit('jump-paragraph', currentQuestion.correct_answer!)"
                >
                  定位 [{{ currentQuestion.correct_answer }}]
                </el-button>
              </el-space>
            </div>

            <!-- Practice Mode: Compact 1-Click Paragraph Pills -->
            <div v-if="mode === 'practice' && paragraphLabels.length > 0" class="lr-para-pills">
              <span class="lr-pills-label">选段：</span>
              <button
                v-for="lbl in paragraphLabels"
                :key="lbl"
                type="button"
                class="lr-pill-btn"
                :class="{ 'is-selected': currentAnswer === lbl }"
                :title="currentAnswer === lbl ? `已选 ${lbl} 段，点击取消` : `选择 ${lbl} 段`"
                @click="handlePickParagraph(lbl)"
              >
                {{ lbl }}
              </button>
              <el-button
                v-if="currentAnswer"
                size="small"
                type="primary"
                link
                class="lr-jump-selected"
                @click="emit('jump-paragraph', currentAnswer)"
              >
                定位 [{{ currentAnswer }}]
              </el-button>
            </div>
          </el-card>
        </div>
      </Transition>
    </div>
  </Teleport>
</template>

<style scoped>
.floating-lr-wrap {
  position: fixed;
  bottom: 18px;
  left: 50%;
  transform: translateX(-50%);
  z-index: 39;
  max-width: min(760px, calc(100vw - 24px));
  width: auto;
  overflow: visible;
}

.floating-lr-fade-enter-active,
.floating-lr-fade-leave-active {
  transition:
    opacity 0.2s ease,
    transform 0.2s ease;
}

.floating-lr-fade-enter-from,
.floating-lr-fade-leave-to {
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

.lr-floating-card {
  width: min(760px, calc(100vw - 24px));
  border-radius: 14px;
  border: 1px solid var(--el-border-color-light);
  box-shadow: 0 8px 28px rgba(0, 0, 0, 0.14);
}

.lr-card-header {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 8px;
  margin-bottom: 6px;
}

.lr-card-title {
  display: flex;
  align-items: center;
  gap: 6px;
  flex-wrap: wrap;
  min-width: 0;
}

.lr-title-text {
  font-size: 13px;
  font-weight: 700;
  color: var(--el-text-color-primary);
}

.lr-q-tag {
  font-weight: 600;
  font-variant-numeric: tabular-nums;
}

.lr-nav-group {
  margin-left: 2px;
}

.lr-card-actions {
  display: flex;
  align-items: center;
  gap: 4px;
  flex-shrink: 0;
}

.lr-stem-row {
  display: flex;
  align-items: flex-start;
  gap: 6px;
  font-family: 'Times New Roman', Georgia, serif;
  font-size: 14.5px;
  line-height: 1.5;
  color: var(--el-text-color-primary);
  padding: 6px 8px;
  border-radius: 8px;
  background-color: var(--el-fill-color-lighter);
}

.lr-stem-no {
  font-weight: 700;
  color: var(--el-color-primary);
  flex-shrink: 0;
}

.lr-stem-text {
  flex: 1;
  min-width: 0;
}

.lr-stem-status {
  flex-shrink: 0;
}

.lr-para-pills {
  display: flex;
  align-items: center;
  flex-wrap: wrap;
  gap: 4px;
  margin-top: 7px;
}

.lr-pills-label {
  font-size: 12px;
  color: var(--el-text-color-secondary);
  margin-right: 2px;
}

.lr-pill-btn {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  min-width: 26px;
  height: 24px;
  padding: 0 6px;
  border-radius: 6px;
  border: 1px solid var(--el-border-color);
  background-color: var(--el-fill-color-blank);
  color: var(--el-text-color-primary);
  font-family: 'Times New Roman', Georgia, serif;
  font-size: 13px;
  font-weight: 700;
  cursor: pointer;
  transition:
    background-color 0.15s,
    border-color 0.15s,
    color 0.15s;
}

.lr-pill-btn:hover {
  background-color: var(--el-color-primary-light-9);
  border-color: var(--el-color-primary-light-5);
  color: var(--el-color-primary);
}

.lr-pill-btn.is-selected {
  background-color: var(--el-color-primary);
  border-color: var(--el-color-primary);
  color: #fff;
}

.lr-jump-selected {
  margin-left: auto;
  font-size: 12px;
}
</style>
