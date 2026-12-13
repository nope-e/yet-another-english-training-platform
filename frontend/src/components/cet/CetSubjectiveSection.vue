<script setup lang="ts">
import { computed, ref, watch } from 'vue'
import { ElMessage } from 'element-plus'
import { EditPen } from '@element-plus/icons-vue'
import { sessionsApi } from '@/api'
import type { PracticeSessionItem, SessionDetail } from '@/types'

const props = defineProps<{
  item: PracticeSessionItem
  mode: 'browse' | 'practice' | 'review'
  sessionId?: number
  answers?: Record<number, string>
  showAnswers?: boolean
  includeAnswerLines?: boolean
  showAnswersInPrint?: boolean
}>()

const emit = defineEmits<{
  (e: 'answer', questionId: number, val: string): void
  (e: 'graded', updated: SessionDetail): void
  (e: 'attempt-answer'): void
}>()

const question = computed(() => props.item.questions[0])
const isWriting = computed(() => props.item.group_type === 'writing')

const textValue = computed({
  get: () => (question.value && props.answers ? props.answers[question.value.id] || '' : ''),
  set: (v: string) => {
    if (props.mode === 'practice' && question.value) {
      emit('answer', question.value.id, v)
    }
  },
})

const wordCount = computed(() => {
  const cleaned = textValue.value.trim()
  if (!cleaned) return 0
  return cleaned.split(/\s+/).filter(Boolean).length
})

const selfScore = ref<number>(question.value?.score ?? 75)
const selfComment = ref<string>(question.value?.ai_feedback?.comment || '')
const grading = ref(false)

watch(
  () => question.value,
  (q) => {
    if (q) {
      selfScore.value = q.score ?? 75
      selfComment.value = q.ai_feedback?.comment || ''
    }
  },
)

async function submitSelfGrade() {
  if (!props.sessionId || !question.value?.user_answer_id) {
    ElMessage.warning('未找到对应的答题记录')
    return
  }
  grading.value = true
  try {
    const updated = await sessionsApi.selfGrade(props.sessionId, question.value.user_answer_id, {
      score: selfScore.value,
      comment: selfComment.value.trim() || undefined,
    })
    ElMessage.success('自评打分已保存，710 总估分已同步更新')
    emit('graded', updated)
  } finally {
    grading.value = false
  }
}
</script>

<template>
  <div class="cet-subjective">
    <!-- Directions printed in authentic CET italic/serif style -->
    <p v-if="item.directions" class="cet-directions-text">
      <strong class="cet-directions-label">Directions: </strong>
      <span>{{ item.directions.replace(/^Directions:\s*/i, '') }}</span>
    </p>

    <!-- Translation Chinese source passage -->
    <div v-if="!isWriting && item.content?.passage" class="cet-translation-passage">
      {{ item.content.passage }}
    </div>

    <!-- Browse Mode: Clean CET Answer Sheet Preview + Login CTA -->
    <template v-if="mode === 'browse'">
      <div class="cet-browse-action no-print">
        <el-button type="primary" plain size="small" :icon="EditPen" @click="emit('attempt-answer')">
          {{ isWriting ? '登录并在线作答作文（支持自评计入710估分）' : '登录并在线作答翻译（支持自评计入710估分）' }}
        </el-button>
      </div>

      <!-- Browse Mode Reference Answer (when showAnswers is enabled) -->
      <div
        v-if="showAnswers"
        class="cet-subjective-ref"
        :class="{ 'no-print': showAnswersInPrint === false }"
      >
        <div class="cet-subjective-ref-title">
          {{ isWriting ? '参考范文 / 评分提示' : '参考译文 / 评分提示' }}
        </div>
        <div v-if="question?.reference_answer" class="cet-subjective-ref-body">
          {{ question.reference_answer }}
        </div>
        <div v-else class="cet-subjective-ref-empty">
          本题为主观开放题，暂无内置参考{{ isWriting ? '范文' : '译文' }}，建议点击上方按钮在线作答并按 CET 官方评分档位自评。
        </div>
        <div v-if="question?.explanation" class="cet-subjective-ref-exp">
          {{ question.explanation }}
        </div>
      </div>

      <!-- Authentic CET ruled lines for PDF export (and subtle preview) -->
      <div
        v-if="includeAnswerLines !== false"
        class="cet-ruled-lines"
        :class="{ 'print-only-lines': true }"
      >
        <div v-for="n in isWriting ? 12 : 8" :key="n" class="cet-ruled-line" />
      </div>
    </template>

    <!-- Practice / Review Mode: Element Plus Answer Editor -->
    <template v-else>
      <div class="cet-editor-box no-print">
        <div class="cet-editor-header">
          <el-text tag="b" size="small">
            {{ isWriting ? '答题区 · 英文作文 (Answer Sheet 1)' : '答题区 · 英文译文 (Answer Sheet 2)' }}
          </el-text>
          <el-space :size="8">
            <el-tag size="small" type="primary" effect="plain">
              已写 {{ wordCount }} words
            </el-tag>
            <el-text v-if="isWriting" type="info" size="small">
              建议字数：{{ item.exam_type === 'cet6' ? '150–200 词' : '120–180 词' }}
            </el-text>
          </el-space>
        </div>

        <el-input
          v-model="textValue"
          type="textarea"
          :rows="isWriting ? 10 : 7"
          :readonly="mode === 'review'"
          resize="vertical"
          class="cet-serif-input"
          :placeholder="isWriting ? 'Start writing your essay here...' : '在此输入你的英文译文...'"
        />
      </div>

      <!-- Print representation of user's subjective answer in practice / report PDF -->
      <div v-if="showAnswersInPrint !== false && textValue" class="print-only-answer">
        <div class="print-answer-title">
          {{ mode === 'review' ? '【考生作答】' : '【当前作答】' }}（{{ wordCount }} words{{ question?.score != null ? ` · 自评 ${question.score} 分` : '' }}）
        </div>
        <div class="print-answer-body">{{ textValue }}</div>
      </div>

      <div
        v-else-if="includeAnswerLines !== false"
        class="cet-ruled-lines print-only-lines"
      >
        <div v-for="n in isWriting ? 12 : 8" :key="n" class="cet-ruled-line" />
      </div>

      <!-- Review Mode Self-Grading Card -->
      <el-card
        v-if="mode === 'review' && question"
        shadow="never"
        class="cet-self-grade-card no-print"
      >
        <template #header>
          <div class="grade-card-header">
            <el-text tag="b">主观题自评打分（满分 {{ question.weight }} 分）</el-text>
            <el-tag :type="question.score != null ? 'success' : 'warning'" size="small">
              {{ question.score != null ? `当前得分 ${question.score} / ${question.weight}` : '尚未自评' }}
            </el-tag>
          </div>
        </template>

        <el-space direction="vertical" fill style="width: 100%" :size="12">
          <el-alert
            type="info"
            :closable="false"
            title="CET 官方评分档位参考：85–106.5 分（切题流畅、结构多样）｜ 64–84 分（内容完整、少量小错）｜ 42–63 分（基本达意）"
          />
          <div class="grade-slider-row">
            <el-slider
              v-model="selfScore"
              :min="0"
              :max="question.weight"
              :step="0.5"
              style="flex: 1"
            />
            <el-input-number
              v-model="selfScore"
              :min="0"
              :max="question.weight"
              :step="0.5"
              size="small"
              style="width: 118px"
            />
          </div>
          <el-input
            v-model="selfComment"
            type="textarea"
            :rows="2"
            placeholder="写下你的自评复盘笔记（如高级词汇替换、语法修正点）..."
          />
          <div style="display: flex; justify-content: flex-end">
            <el-button type="primary" size="small" :loading="grading" @click="submitSelfGrade">
              保存自评分数并更新 710 总估分
            </el-button>
          </div>
        </el-space>
      </el-card>
    </template>
  </div>
</template>

<style scoped>
.cet-subjective {
  margin-top: 8px;
}

.cet-directions-text {
  font-family: 'Times New Roman', Georgia, 'SimSun', 'Songti SC', serif;
  font-size: 15.5px;
  line-height: 1.72;
  color: var(--cet-paper-ink-soft);
  text-align: justify;
  margin: 0 0 14px;
}

.cet-directions-label {
  font-weight: 700;
  font-style: normal;
  color: var(--cet-paper-ink);
}

.cet-directions-text > span {
  font-style: italic;
}

.cet-translation-passage {
  font-family: 'SimSun', 'Songti SC', 'Noto Serif SC', Georgia, serif;
  font-size: 16.5px;
  line-height: 1.95;
  text-indent: 2em;
  color: var(--cet-paper-ink);
  margin: 10px 0 16px;
  text-align: justify;
}

.cet-browse-action {
  margin-top: 10px;
  padding: 12px 14px;
  border: 1px dashed var(--el-border-color);
  border-radius: 6px;
  background-color: var(--el-fill-color-lighter);
  display: flex;
  justify-content: center;
}

.cet-subjective-ref {
  margin-top: 12px;
  padding: 12px 14px;
  border-radius: 6px;
  border: 1px solid var(--el-color-success-light-5);
  background-color: var(--el-color-success-light-9);
}

.cet-subjective-ref-title {
  font-size: 13px;
  font-weight: 700;
  color: var(--el-color-success-dark-2);
  margin-bottom: 6px;
}

.cet-subjective-ref-body {
  font-family: 'Times New Roman', Georgia, serif;
  font-size: 14.5px;
  line-height: 1.75;
  color: var(--cet-paper-ink);
  white-space: pre-wrap;
}

.cet-subjective-ref-empty {
  font-size: 13px;
  line-height: 1.6;
  color: var(--el-text-color-secondary);
}

.cet-subjective-ref-exp {
  margin-top: 8px;
  padding-top: 8px;
  border-top: 1px dashed var(--el-color-success-light-5);
  font-size: 13px;
  line-height: 1.65;
  color: var(--el-text-color-regular);
  white-space: pre-wrap;
}

.cet-editor-box {
  margin-top: 12px;
}

.cet-editor-header {
  display: flex;
  align-items: center;
  justify-content: space-between;
  margin-bottom: 8px;
}

.cet-serif-input :deep(textarea) {
  font-family: 'Times New Roman', Georgia, serif;
  font-size: 15px;
  line-height: 1.75;
}

.cet-self-grade-card {
  margin-top: 14px;
  background-color: var(--el-color-primary-light-9);
  border-color: var(--el-color-primary-light-7);
}

.grade-card-header {
  display: flex;
  align-items: center;
  justify-content: space-between;
}

.grade-slider-row {
  display: flex;
  align-items: center;
  gap: 16px;
}

.cet-ruled-lines {
  margin-top: 14px;
}

.print-only-lines {
  display: none;
}

.cet-ruled-line {
  height: 28px;
  border-bottom: 1px solid var(--cet-paper-rule);
}

.print-only-answer {
  display: none;
}

@media print {
  .print-only-lines {
    display: block !important;
  }

  .print-only-answer {
    display: block !important;
    margin-top: 12px;
    padding: 10px 12px;
    border: 1px solid #666;
    font-family: 'Times New Roman', Georgia, 'SimSun', serif;
    font-size: 13px;
    line-height: 1.65;
  }

  .print-answer-title {
    font-weight: 700;
    margin-bottom: 6px;
  }

  .print-answer-body {
    white-space: pre-wrap;
  }
}
</style>
