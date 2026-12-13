<script setup lang="ts">
import { computed } from 'vue'
import { Flag, Star, StarFilled } from '@element-plus/icons-vue'
import type { OptionItem, PracticeQuestion, PracticeSessionItem } from '@/types'

const props = defineProps<{
  item: PracticeSessionItem
  passageIndex: number
  mode: 'browse' | 'practice' | 'review'
  answers?: Record<number, string>
  flaggedIds?: Set<number>
  showAnswers?: boolean
  showAnswersInPrint?: boolean
  focusedQuestionId?: number | null
}>()

const emit = defineEmits<{
  (e: 'answer', questionId: number, val: string): void
  (e: 'toggle-flag', questionId: number): void
  (e: 'toggle-bookmark', question: PracticeQuestion): void
  (e: 'toggle-wrong-book', question: PracticeQuestion): void
  (e: 'attempt-answer'): void
  (e: 'focus-question', questionId: number): void
}>()

const paragraphs = computed<string[]>(() => props.item.content?.paragraphs || [])
const passageLabel = computed<string>(() => {
  if (props.item.content?.passage_label) return props.item.content.passage_label
  return props.passageIndex === 0 ? 'Passage One' : `Passage ${props.passageIndex === 1 ? 'Two' : props.passageIndex + 1}`
})

function isTwoColumn(options: OptionItem[] | null): boolean {
  if (!options || options.length !== 4) return false
  return options.every((o) => o.text.length <= 32)
}

function handleQuestionFocus(qId: number) {
  if (props.mode === 'practice') {
    emit('focus-question', qId)
  }
}

function handleOptionClick(qId: number, label: string) {
  if (props.mode === 'browse') {
    emit('attempt-answer')
    return
  }
  if (props.mode === 'practice') {
    emit('focus-question', qId)
    const current = props.answers?.[qId]
    emit('answer', qId, current === label ? '' : label)
  }
}
</script>

<template>
  <div class="cet-careful-reading">
    <div class="cet-passage-heading">{{ passageLabel }}</div>
    <div v-if="item.intro" class="cet-passage-intro">
      {{ item.intro }}
    </div>

    <!-- Authentic CET Serif Paragraphs -->
    <div class="cet-passage-paragraphs">
      <p v-for="(p, idx) in paragraphs" :key="idx" class="cet-passage-p">
        {{ p }}
      </p>
    </div>

    <!-- Questions right beneath the passage -->
    <div class="cet-cr-questions">
      <div
        v-for="q in item.questions"
        :id="`cet-q-${q.id}`"
        :key="q.id"
        class="cet-cr-qblock"
        :class="{
          'is-focused': mode === 'practice' && focusedQuestionId === q.id,
          'is-review-correct': mode === 'review' && q.is_correct === true,
          'is-review-wrong': mode === 'review' && q.is_correct === false,
        }"
        @click="handleQuestionFocus(q.id)"
      >
        <div class="cr-q-header">
          <div class="cr-q-stem">
            <span
              class="cr-q-no"
              :class="{
                'is-interactive': mode === 'practice',
                'is-focused': mode === 'practice' && focusedQuestionId === q.id,
              }"
              :title="mode === 'practice' ? '点击定位键盘答题焦点' : undefined"
            >
              {{ q.display_no ?? q.order_in_group }}.
            </span>
            <span>{{ q.stem }}</span>
          </div>

          <el-tooltip
            v-if="mode === 'practice'"
            :content="flaggedIds?.has(q.id) ? '取消存疑标记' : '标记存疑'"
            placement="top"
          >
            <el-button
              class="no-print"
              circle
              size="small"
              :type="flaggedIds?.has(q.id) ? 'warning' : 'default'"
              plain
              :icon="Flag"
              @click="emit('toggle-flag', q.id)"
            />
          </el-tooltip>
        </div>

        <div class="cr-options" :class="{ 'is-two-col': isTwoColumn(q.options) }">
          <div
            v-for="opt in q.options || []"
            :key="opt.label"
            class="cr-option"
            :class="{
              'is-interactive': mode === 'practice',
              'is-browse': mode === 'browse',
              'is-selected': mode === 'practice' && answers?.[q.id] === opt.label,
              'is-print-selected':
                mode === 'practice' &&
                showAnswersInPrint !== false &&
                answers?.[q.id] === opt.label,
              'is-correct':
                (mode === 'review' || (mode === 'browse' && showAnswers)) &&
                opt.label === q.correct_answer,
              'is-print-correct':
                (mode === 'review' || (mode === 'browse' && showAnswers)) &&
                showAnswersInPrint !== false &&
                opt.label === q.correct_answer,
              'is-wrong':
                mode === 'review' &&
                answers?.[q.id] === opt.label &&
                opt.label !== q.correct_answer,
            }"
            @click="handleOptionClick(q.id, opt.label)"
          >
            <span class="cr-opt-label">{{ opt.label }})</span>
            <span>{{ opt.text }}</span>
          </div>
        </div>

        <div
          v-if="mode === 'review'"
          class="cr-review-meta"
          :class="{ 'no-print': showAnswersInPrint === false }"
        >
          <el-space :size="12" wrap>
            <el-text size="small">
              你的选择：
              <el-text size="small" tag="b" :type="q.is_correct ? 'success' : 'danger'">
                {{ answers?.[q.id] || '未作答' }}
              </el-text>
            </el-text>
            <el-text size="small">
              正确答案：
              <el-text size="small" tag="b" type="success">{{ q.correct_answer }}</el-text>
            </el-text>
            <el-button
              class="no-print"
              size="small"
              link
              :type="q.is_bookmarked ? 'warning' : 'info'"
              @click="emit('toggle-bookmark', q)"
            >
              <el-icon style="margin-right: 2px">
                <StarFilled v-if="q.is_bookmarked" />
                <Star v-else />
              </el-icon>
              {{ q.is_bookmarked ? '已收藏' : '收藏' }}
            </el-button>
            <el-button
              class="no-print"
              size="small"
              link
              :type="q.is_in_wrong_book ? 'danger' : 'info'"
              @click="emit('toggle-wrong-book', q)"
            >
              {{ q.is_in_wrong_book ? '在错题本' : '加入错题本' }}
            </el-button>
          </el-space>
        </div>
        <div
          v-else-if="mode === 'browse' && showAnswers && (q.correct_answer || q.explanation)"
          class="cr-review-meta"
          :class="{ 'no-print': showAnswersInPrint === false }"
        >
          <el-text v-if="q.correct_answer" size="small">
            参考答案：
            <el-text size="small" tag="b" type="success">{{ q.correct_answer }}</el-text>
          </el-text>
          <div v-if="q.explanation" class="cr-browse-explanation">
            {{ q.explanation }}
          </div>
        </div>
      </div>
    </div>
  </div>
</template>

<style scoped>
.cet-careful-reading {
  margin-bottom: 24px;
}

.cet-passage-heading {
  font-family: 'Times New Roman', Georgia, serif;
  font-size: 16px;
  font-weight: 700;
  color: var(--cet-paper-ink);
  margin: 14px 0 4px;
}

.cet-passage-intro {
  font-family: 'Times New Roman', Georgia, serif;
  font-style: italic;
  font-weight: 700;
  font-size: 14.5px;
  color: var(--cet-paper-ink-soft);
  margin-bottom: 12px;
}

.cet-passage-paragraphs {
  font-family: 'Times New Roman', Georgia, serif;
  font-size: 15.5px;
  line-height: 1.82;
  color: var(--cet-paper-ink-soft);
  text-align: justify;
  margin-bottom: 16px;
}

.cet-passage-p {
  text-indent: 2em;
  margin: 0 0 10px;
}

.cet-cr-questions {
  display: flex;
  flex-direction: column;
  gap: 12px;
}

.cet-cr-qblock {
  scroll-margin-top: 84px;
  padding: 6px 8px;
  border-radius: 6px;
  break-inside: avoid;
  transition: background-color 0.15s ease;
}

.cet-cr-qblock.is-focused {
  background-color: color-mix(in srgb, var(--el-color-primary) 5%, transparent);
}

.cet-cr-qblock.is-review-correct {
  background-color: rgba(103, 194, 58, 0.06);
}

.cet-cr-qblock.is-review-wrong {
  background-color: rgba(245, 108, 108, 0.06);
}

.cr-q-header {
  display: flex;
  align-items: flex-start;
  justify-content: space-between;
  gap: 10px;
  margin-bottom: 6px;
}

.cr-q-stem {
  font-family: 'Times New Roman', Georgia, serif;
  font-size: 15px;
  font-weight: 700;
  line-height: 1.65;
  color: var(--cet-paper-ink);
}

.cr-q-no {
  position: relative;
  display: inline-flex;
  align-items: center;
  justify-content: center;
  margin-right: 6px;
  padding: 0 4px;
  border-radius: 5px;
  transition: background-color 0.15s ease, color 0.15s ease, box-shadow 0.15s ease;
}

.cr-q-no.is-interactive {
  cursor: pointer;
}

.cr-q-no.is-interactive:hover:not(.is-focused) {
  background-color: var(--el-color-primary-light-9);
  color: var(--el-color-primary);
}

.cr-q-no.is-focused {
  background-color: var(--el-color-primary);
  color: #fff;
  box-shadow: 0 0 0 2.5px var(--el-color-primary-light-7);
}

.cr-q-no.is-focused::before {
  content: '';
  position: absolute;
  left: -7px;
  top: 50%;
  transform: translateY(-50%);
  width: 0;
  height: 0;
  border-top: 4px solid transparent;
  border-bottom: 4px solid transparent;
  border-left: 5px solid var(--el-color-primary);
}

.cr-options {
  display: grid;
  grid-template-columns: 1fr;
  gap: 2px 24px;
  padding-left: 22px;
}

.cr-options.is-two-col {
  grid-template-columns: repeat(2, minmax(0, 1fr));
  grid-template-rows: repeat(2, auto);
  grid-auto-flow: column;
}

.cr-option {
  font-family: 'Times New Roman', Georgia, serif;
  font-size: 15px;
  line-height: 1.6;
  color: var(--cet-paper-ink-soft);
  display: flex;
  align-items: baseline;
  gap: 6px;
  padding: 3px 8px;
  border-radius: 5px;
  border: 1px solid transparent;
  transition: all 0.15s;
}

.cr-option.is-interactive {
  cursor: pointer;
}

.cr-option.is-interactive:hover {
  background-color: var(--el-color-primary-light-9);
  border-color: var(--el-color-primary-light-7);
}

.cr-option.is-browse {
  cursor: pointer;
}

.cr-option.is-browse:hover {
  background-color: var(--el-fill-color-lighter);
}

.cr-option.is-selected {
  background-color: var(--el-color-primary-light-9);
  border-color: var(--el-color-primary);
  color: var(--el-color-primary-dark-2);
  font-weight: 600;
}

.cr-option.is-correct {
  background-color: var(--el-color-success-light-9);
  border-color: var(--el-color-success);
  color: var(--el-color-success-dark-2);
  font-weight: 600;
}

.cr-option.is-wrong {
  background-color: var(--el-color-danger-light-9);
  border-color: var(--el-color-danger);
  color: var(--el-color-danger-dark-2);
}

.cr-opt-label {
  font-weight: 700;
  flex-shrink: 0;
}

.cr-review-meta {
  margin-top: 6px;
  padding-left: 24px;
  padding-top: 4px;
  border-top: 1px dashed var(--el-border-color-lighter);
}

.cr-browse-explanation {
  margin-top: 4px;
  font-size: 13px;
  line-height: 1.6;
  color: var(--el-text-color-secondary);
  white-space: pre-wrap;
}

@media (max-width: 640px) {
  .cr-options.is-two-col {
    grid-template-columns: 1fr;
    grid-template-rows: auto;
    grid-auto-flow: row;
  }
}

@media print {
  .cet-cr-qblock {
    padding: 3px 0;
    background: transparent !important;
  }

  .cr-q-no.is-focused {
    background: transparent !important;
    color: #111 !important;
    box-shadow: none !important;
    padding: 0 !important;
  }

  .cr-q-no.is-focused::before {
    display: none !important;
  }

  .cr-option {
    padding: 1px 0;
    border-color: transparent !important;
    background: transparent !important;
    color: #111 !important;
  }

  .cr-option.is-print-correct,
  .cr-option.is-print-selected {
    font-weight: 700;
    text-decoration: underline;
  }

  .cr-option.is-print-selected::after {
    content: ' ✓';
    text-decoration: none;
  }
}
</style>
