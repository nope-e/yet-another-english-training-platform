<script setup lang="ts">
import { computed, ref, watch } from 'vue'
import { ElMessage } from 'element-plus'
import { sessionsApi } from '@/api'
import type { PracticeSessionItem, SessionDetail } from '@/types'

const props = defineProps<{
  item: PracticeSessionItem
  sessionId: number
  answers: Record<number, string>
  reviewMode?: boolean
}>()

const emit = defineEmits<{
  (e: 'answer', questionId: number, val: string): void
  (e: 'graded', updated: SessionDetail): void
}>()

const question = computed(() => props.item.questions[0])
const isWriting = computed(() => props.item.group_type === 'writing')

const textValue = computed({
  get: () => (question.value ? props.answers[question.value.id] || '' : ''),
  set: (v: string) => {
    if (question.value) emit('answer', question.value.id, v)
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
  if (!question.value?.user_answer_id) {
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
  <div class="grid grid-cols-1 lg:grid-cols-12 gap-5">
    <!-- Left: Prompt / Chinese Passage -->
    <div class="lg:col-span-5 bg-white rounded-2xl border border-slate-200 p-6 space-y-4">
      <div class="flex items-center justify-between">
        <el-tag type="primary" effect="dark">
          {{ isWriting ? 'Part I · 写作 (Writing)' : 'Part IV · 翻译 (Translation)' }}
        </el-tag>
        <span class="text-xs text-slate-400">满分 106.5 分 · 建议 30 分钟</span>
      </div>

      <p v-if="item.directions" class="text-sm text-slate-700 leading-relaxed exam-serif">
        {{ item.directions }}
      </p>

      <div
        v-if="!isWriting && item.content?.passage"
        class="p-4 rounded-xl bg-amber-50/60 border border-amber-200 text-base leading-8 text-slate-800"
      >
        {{ item.content.passage }}
      </div>

      <div class="text-xs text-slate-500 bg-slate-50 rounded-xl p-3.5 space-y-1">
        <div class="font-semibold text-slate-700">评分参考维度（CET 官方档位）：</div>
        <div>· 85–106.5 分：切题/准确流畅，语法结构多样，极少语言错误</div>
        <div>· 64–84 分：内容完整、表达清楚，有少量非严重语法错误</div>
        <div>· 42–63 分：基本达意，存在较多语言或表达不连贯之处</div>
      </div>
    </div>

    <!-- Right: Editor + Post-submit Self-Grading -->
    <div class="lg:col-span-7 bg-white rounded-2xl border border-slate-200 p-6 space-y-4">
      <div class="flex items-center justify-between">
        <div class="font-semibold text-slate-900 text-sm">
          {{ isWriting ? '你的英文作文' : '你的英文译文' }}
        </div>
        <div class="text-xs text-slate-500">
          词数：<b class="text-indigo-600">{{ wordCount }}</b> words
          <span v-if="isWriting" class="ml-2 text-slate-400">（四级建议 120–180 / 六级 150–200）</span>
        </div>
      </div>

      <el-input
        v-model="textValue"
        type="textarea"
        :rows="12"
        :readonly="reviewMode"
        resize="vertical"
        class="exam-serif"
        :placeholder="isWriting ? 'Start writing your essay here...' : '在此输入你的英文译文...'"
      />

      <!-- Self-Grading Box (Review Mode) -->
      <div
        v-if="reviewMode && question"
        class="bg-indigo-50/50 border border-indigo-200 rounded-xl p-4 space-y-3"
      >
        <div class="flex items-center justify-between">
          <div class="text-sm font-bold text-indigo-900">主观题自评打分</div>
          <span class="text-xs text-indigo-600">
            当前得分：<b>{{ question.score ?? '未自评' }}</b> / {{ question.weight }}
          </span>
        </div>

        <div class="flex items-center gap-4">
          <el-slider
            v-model="selfScore"
            :min="0"
            :max="question.weight"
            :step="0.5"
            class="flex-1"
          />
          <el-input-number
            v-model="selfScore"
            :min="0"
            :max="question.weight"
            :step="0.5"
            size="small"
            class="w-28"
          />
        </div>

        <el-input
          v-model="selfComment"
          type="textarea"
          :rows="2"
          placeholder="写下你的自评复盘（如高级词汇替换、语法修正点，预留未来 AI 批改位）..."
        />

        <div class="flex justify-end">
          <el-button type="primary" size="small" :loading="grading" @click="submitSelfGrade">
            保存自评分数并更新 710 总估分
          </el-button>
        </div>
      </div>
    </div>
  </div>
</template>
