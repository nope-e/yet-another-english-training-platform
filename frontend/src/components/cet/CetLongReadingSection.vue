<script setup lang="ts">
import { computed, ref } from 'vue'
import { Star, StarFilled } from '@element-plus/icons-vue'
import type { PracticeQuestion, PracticeSessionItem } from '@/types'

const props = defineProps<{
  item: PracticeSessionItem
  mode: 'browse' | 'practice' | 'review'
  answers?: Record<number, string>
  showAnswers?: boolean
  showAnswersInPrint?: boolean
  focusedQuestionId?: number | null
}>()

const emit = defineEmits<{
  (e: 'answer', questionId: number, val: string): void
  (e: 'toggle-bookmark', question: PracticeQuestion): void
  (e: 'toggle-wrong-book', question: PracticeQuestion): void
  (e: 'attempt-answer'): void
  (e: 'focus-question', questionId: number): void
}>()

interface LabeledParagraph {
  label: string
  text: string
}

const paragraphs = computed<LabeledParagraph[]>(() => props.item.content?.paragraphs || [])
const paragraphLabels = computed(() => paragraphs.value.map((p) => p.label))
const highlightedLabel = ref<string | null>(null)

function jumpToParagraph(label: string) {
  highlightedLabel.value = label
  const el = document.getElementById(`cet-lr-para-${props.item.item_id}-${label}`)
  el?.scrollIntoView({ behavior: 'smooth', block: 'center' })
}

function handleQuestionFocus(qId: number) {
  if (props.mode === 'practice') {
    emit('focus-question', qId)
  }
}

function handleSelectChange(qId: number, val: string | undefined) {
  emit('focus-question', qId)
  emit('answer', qId, val ?? '')
}
</script>

<template>
  <div class="cet-long-reading">
    <!-- Centered Bold CET Article Title -->
    <h3 v-if="item.title" class="cet-article-title">
      {{ item.title }}
    </h3>

    <!-- Quick Paragraph Jump Strip (hidden in print) -->
    <div v-if="paragraphLabels.length > 0" class="cet-para-jump-bar no-print">
      <el-text size="small" type="info" style="margin-right: 6px">段落速跳：</el-text>
      <el-space wrap :size="4">
        <el-check-tag
          v-for="lbl in paragraphLabels"
          :key="lbl"
          :checked="highlightedLabel === lbl"
          size="small"
          @change="jumpToParagraph(lbl)"
        >
          {{ lbl }}
        </el-check-tag>
      </el-space>
    </div>

    <!-- Continuous Labeled Paragraphs [A] .. [N] with hanging indent -->
    <div class="cet-lr-paragraphs">
      <div
        v-for="p in paragraphs"
        :id="`cet-lr-para-${item.item_id}-${p.label}`"
        :key="p.label"
        class="cet-lr-para"
        :class="{ 'is-highlighted': highlightedLabel === p.label }"
      >
        <span class="cet-lr-label">{{ p.label }})</span>
        <span class="cet-lr-text">{{ p.text }}</span>
      </div>
    </div>

    <!-- Matching Statements (36–45) right below passage just like official CET booklet -->
    <div class="cet-lr-statements">
      <div
        v-for="q in item.questions"
        :id="`cet-q-${q.id}`"
        :key="q.id"
        class="cet-lr-statement"
        :class="{
          'is-focused': mode === 'practice' && focusedQuestionId === q.id,
          'is-review-correct': mode === 'review' && q.is_correct === true,
          'is-review-wrong': mode === 'review' && q.is_correct === false,
        }"
        @click="handleQuestionFocus(q.id)"
      >
        <div class="statement-main">
          <span
            class="statement-no"
            :class="{
              'is-interactive': mode === 'practice',
              'is-focused': mode === 'practice' && focusedQuestionId === q.id,
            }"
            :title="mode === 'practice' ? '点击定位键盘答题焦点' : undefined"
          >
            {{ q.display_no ?? q.order_in_group }}.
          </span>
          <span class="statement-text">{{ q.stem }}</span>

          <!-- Browse Mode: Authentic blank slot or answer badge -->
          <template v-if="mode === 'browse'">
            <el-space
              v-if="showAnswers && q.correct_answer"
              :size="6"
              style="flex-shrink: 0"
              :class="{ 'no-print': showAnswersInPrint === false }"
            >
              <el-tag size="small" type="success" effect="light">
                答案：{{ q.correct_answer }}
              </el-tag>
              <el-button
                class="no-print"
                size="small"
                type="primary"
                link
                @click="jumpToParagraph(q.correct_answer!)"
              >
                定位 [{{ q.correct_answer }}]
              </el-button>
            </el-space>
            <span
              v-else
              class="cet-lr-blank-slot"
              title="登录后可在线作答"
              @click="emit('attempt-answer')"
            >
              [ &nbsp;&nbsp;&nbsp; ]
            </span>
          </template>

          <!-- Practice Mode: Element Plus Select -->
          <el-select
            v-else-if="mode === 'practice'"
            :model-value="answers?.[q.id] || ''"
            placeholder="选段"
            size="small"
            clearable
            class="no-print"
            style="width: 82px; flex-shrink: 0"
            @change="(val: string | undefined) => handleSelectChange(q.id, val)"
          >
            <el-option v-for="lbl in paragraphLabels" :key="lbl" :label="lbl" :value="lbl" />
          </el-select>

          <!-- Review Mode: Tag summary -->
          <el-space v-else :size="6" style="flex-shrink: 0" :class="{ 'no-print': showAnswersInPrint === false }">
            <el-tag size="small" :type="q.is_correct ? 'success' : 'danger'">
              答：{{ answers?.[q.id] || '空' }}
            </el-tag>
            <el-tag size="small" type="success" effect="plain">
              正：{{ q.correct_answer }}
            </el-tag>
          </el-space>
        </div>

        <!-- Review helper controls -->
        <div v-if="mode === 'review'" class="statement-review-tools no-print">
          <el-button
            v-if="q.correct_answer"
            size="small"
            type="primary"
            link
            @click="jumpToParagraph(q.correct_answer!)"
          >
            定位至 [{{ q.correct_answer }}] 段
          </el-button>
          <el-button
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
            size="small"
            link
            :type="q.is_in_wrong_book ? 'danger' : 'info'"
            @click="emit('toggle-wrong-book', q)"
          >
            {{ q.is_in_wrong_book ? '在错题本' : '加入错题本' }}
          </el-button>
        </div>
      </div>
    </div>
  </div>
</template>

<style scoped>
.cet-long-reading {
  margin-bottom: 24px;
}

.cet-article-title {
  font-family: 'Times New Roman', Georgia, serif;
  font-size: 18px;
  font-weight: 700;
  text-align: center;
  color: var(--cet-paper-ink);
  margin: 14px 0 12px;
  line-height: 1.4;
}

.cet-para-jump-bar {
  display: flex;
  align-items: center;
  flex-wrap: wrap;
  gap: 4px;
  padding: 8px 12px;
  margin-bottom: 12px;
  background-color: var(--el-fill-color-lighter);
  border-radius: 6px;
}

.cet-lr-paragraphs {
  font-family: 'Times New Roman', Georgia, serif;
  font-size: 15px;
  line-height: 1.78;
  color: var(--cet-paper-ink-soft);
  text-align: justify;
}

.cet-lr-para {
  display: flex;
  align-items: flex-start;
  gap: 8px;
  margin: 0 0 10px;
  padding: 4px 6px;
  border-radius: 4px;
  scroll-margin-top: 96px;
  transition: background-color 0.2s;
}

.cet-lr-label {
  font-weight: 700;
  min-width: 24px;
  flex-shrink: 0;
  color: var(--cet-paper-ink);
}

.cet-lr-text {
  flex: 1;
}

.cet-lr-para.is-highlighted {
  background-color: var(--el-color-warning-light-9);
  outline: 1px solid var(--el-color-warning-light-5);
}

.cet-lr-statements {
  margin-top: 18px;
  padding-top: 14px;
  border-top: 1px solid var(--cet-paper-divider);
  display: flex;
  flex-direction: column;
  gap: 10px;
}

.cet-lr-statement {
  scroll-margin-top: 84px;
  padding: 6px 8px;
  border-radius: 6px;
  break-inside: avoid;
  transition: background-color 0.15s ease;
}

.cet-lr-statement.is-focused {
  background-color: color-mix(in srgb, var(--el-color-primary) 5%, transparent);
}

.cet-lr-statement.is-review-correct {
  background-color: rgba(103, 194, 58, 0.06);
}

.cet-lr-statement.is-review-wrong {
  background-color: rgba(245, 108, 108, 0.06);
}

.statement-main {
  display: flex;
  align-items: flex-start;
  gap: 8px;
  font-family: 'Times New Roman', Georgia, serif;
  font-size: 15px;
  line-height: 1.65;
  color: var(--cet-paper-ink-soft);
}

.statement-no {
  position: relative;
  display: inline-flex;
  align-items: center;
  justify-content: center;
  font-weight: 700;
  min-width: 28px;
  padding: 0 4px;
  border-radius: 5px;
  flex-shrink: 0;
  transition: background-color 0.15s ease, color 0.15s ease, box-shadow 0.15s ease;
}

.statement-no.is-interactive {
  cursor: pointer;
}

.statement-no.is-interactive:hover:not(.is-focused) {
  background-color: var(--el-color-primary-light-9);
  color: var(--el-color-primary);
}

.statement-no.is-focused {
  background-color: var(--el-color-primary);
  color: #fff;
  box-shadow: 0 0 0 2.5px var(--el-color-primary-light-7);
}

.statement-no.is-focused::before {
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

.statement-text {
  flex: 1;
}

.cet-lr-blank-slot {
  font-weight: 700;
  flex-shrink: 0;
  color: var(--cet-paper-ink);
  cursor: pointer;
}

.statement-review-tools {
  margin-top: 4px;
  padding-left: 34px;
  display: flex;
  gap: 12px;
}

@media print {
  .cet-lr-para {
    padding: 0;
    background: transparent !important;
    outline: none !important;
  }

  .cet-lr-statement {
    padding: 3px 0;
    background: transparent !important;
  }

  .statement-no.is-focused {
    background: transparent !important;
    color: #111 !important;
    box-shadow: none !important;
    padding: 0 !important;
  }

  .statement-no.is-focused::before {
    display: none !important;
  }
}
</style>
