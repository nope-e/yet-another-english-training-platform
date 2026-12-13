<script setup lang="ts">
import { computed, ref } from 'vue'
import type { PracticeQuestion, PracticeSessionItem } from '@/types'

const props = defineProps<{
  item: PracticeSessionItem
  answers: Record<number, string>
  reviewMode?: boolean
}>()

const emit = defineEmits<{
  (e: 'answer', questionId: number, val: string): void
}>()

interface WordBankEntry {
  label: string
  word: string
}

const activeQuestionId = ref<number | null>(props.item.questions[0]?.id ?? null)

const wordBank = computed<WordBankEntry[]>(() => props.item.content?.word_bank || [])
const wordByLabel = computed(() => {
  const m: Record<string, string> = {}
  for (const wb of wordBank.value) {
    m[wb.label] = wb.word
  }
  return m
})

// Map default_no (e.g. 26) -> PracticeQuestion so masked_text `{{26}}` links accurately
const questionByDefaultNo = computed(() => {
  const m: Record<number, PracticeQuestion> = {}
  for (const q of props.item.questions) {
    if (q.default_no != null) {
      m[q.default_no] = q
    }
  }
  return m
})

// Map used word-bank label -> list of display_nos using it
const usedLabelMap = computed(() => {
  const m: Record<string, number[]> = {}
  for (const q of props.item.questions) {
    const chosen = props.answers[q.id]
    if (chosen) {
      if (!m[chosen]) m[chosen] = []
      m[chosen].push(q.display_no ?? q.order_in_group)
    }
  }
  return m
})

interface Segment {
  type: 'text' | 'blank'
  text?: string
  question?: PracticeQuestion
}

const parsedParagraphs = computed<Segment[][]>(() => {
  const paras: { masked_text?: string }[] = props.item.content?.paragraphs || []
  return paras.map((p) => {
    const raw = p.masked_text || ''
    const segs: Segment[] = []
    const regex = /\{\{(\d+)\}\}/g
    let lastIndex = 0
    let match: RegExpExecArray | null
    while ((match = regex.exec(raw)) !== null) {
      if (match.index > lastIndex) {
        segs.push({ type: 'text', text: raw.slice(lastIndex, match.index) })
      }
      const origNo = Number(match[1])
      const q = questionByDefaultNo.value[origNo]
      if (q) {
        segs.push({ type: 'blank', question: q })
      } else {
        segs.push({ type: 'text', text: match[0] })
      }
      lastIndex = regex.lastIndex
    }
    if (lastIndex < raw.length) {
      segs.push({ type: 'text', text: raw.slice(lastIndex) })
    }
    return segs
  })
})

function selectWord(label: string) {
  if (props.reviewMode) return
  const targetId = activeQuestionId.value ?? props.item.questions[0]?.id
  if (!targetId) return
  emit('answer', targetId, label)

  // Auto-advance to next unanswered blank
  const curIdx = props.item.questions.findIndex((q) => q.id === targetId)
  const next =
    props.item.questions.slice(curIdx + 1).find((q) => !props.answers[q.id]) ||
    props.item.questions[curIdx + 1]
  if (next) {
    activeQuestionId.value = next.id
  }
}
</script>

<template>
  <div class="grid grid-cols-1 lg:grid-cols-12 gap-5">
    <!-- Left: Masked Article with Inline Interactive Blanks -->
    <div class="lg:col-span-7 bg-white rounded-2xl border border-slate-200 p-6 space-y-4">
      <div class="flex items-center justify-between">
        <el-tag type="primary" effect="dark">选词填空 (Section A)</el-tag>
        <span class="text-xs text-slate-400">
          点击文中空位，再从右侧 A–O 词库点选填入
        </span>
      </div>
      <p v-if="item.directions" class="text-xs text-slate-500 leading-relaxed">
        {{ item.directions }}
      </p>

      <div class="space-y-4 exam-serif text-base leading-8 text-slate-800">
        <p v-for="(segs, pIdx) in parsedParagraphs" :key="pIdx">
          <template v-for="(seg, sIdx) in segs" :key="sIdx">
            <span v-if="seg.type === 'text'">{{ seg.text }}</span>
            <button
              v-else-if="seg.question"
              type="button"
              class="inline-flex items-center gap-1 mx-1 px-2.5 py-0.5 rounded-lg border font-sans text-sm align-baseline transition cursor-pointer"
              :class="[
                reviewMode
                  ? seg.question.is_correct
                    ? 'border-emerald-500 bg-emerald-50 text-emerald-800 font-semibold'
                    : 'border-rose-400 bg-rose-50 text-rose-700 font-semibold'
                  : activeQuestionId === seg.question.id
                    ? 'border-indigo-600 bg-indigo-600 text-white shadow-sm'
                    : answers[seg.question.id]
                      ? 'border-indigo-300 bg-indigo-50 text-indigo-800 font-medium'
                      : 'border-dashed border-slate-400 bg-slate-50 text-slate-500 hover:border-indigo-400',
              ]"
              @click="activeQuestionId = seg.question.id"
            >
              <span class="text-xs opacity-75">{{ seg.question.display_no ?? seg.question.order_in_group }}.</span>
              <span>
                {{
                  answers[seg.question.id]
                    ? `${answers[seg.question.id]} ${wordByLabel[answers[seg.question.id]!] || ''}`
                    : '_____'
                }}
              </span>
              <span
                v-if="reviewMode && !seg.question.is_correct && seg.question.correct_answer"
                class="text-xs text-emerald-700 ml-1"
              >
                (正解: {{ seg.question.correct_answer }} {{ wordByLabel[seg.question.correct_answer] }})
              </span>
            </button>
          </template>
        </p>
      </div>
    </div>

    <!-- Right: Sticky A-O Word Bank -->
    <div class="lg:col-span-5">
      <div class="bg-white rounded-2xl border border-slate-200 p-5 sticky top-20 space-y-4">
        <div class="flex items-center justify-between">
          <h3 class="text-sm font-bold text-slate-900">候选词库 (A – O)</h3>
          <span v-if="!reviewMode && activeQuestionId" class="text-xs text-indigo-600 font-medium">
            当前作答：第
            {{
              item.questions.find((q) => q.id === activeQuestionId)?.display_no ??
              item.questions.find((q) => q.id === activeQuestionId)?.order_in_group
            }}
            空
          </span>
        </div>

        <div class="grid grid-cols-2 sm:grid-cols-3 lg:grid-cols-2 gap-2">
          <button
            v-for="wb in wordBank"
            :key="wb.label"
            type="button"
            :disabled="reviewMode"
            class="flex items-center justify-between px-3 py-2 rounded-xl border text-left text-sm transition cursor-pointer disabled:cursor-default"
            :class="
              usedLabelMap[wb.label]?.length
                ? 'border-slate-200 bg-slate-100 text-slate-400'
                : 'border-slate-200 hover:border-indigo-400 hover:bg-indigo-50 text-slate-800'
            "
            @click="selectWord(wb.label)"
          >
            <span class="truncate">
              <b class="mr-1.5 font-mono text-indigo-600">{{ wb.label }})</b>
              <span :class="{ 'line-through': usedLabelMap[wb.label]?.length }">{{ wb.word }}</span>
            </span>
            <span
              v-if="usedLabelMap[wb.label]?.length"
              class="text-[11px] bg-indigo-100 text-indigo-700 px-1.5 rounded font-semibold shrink-0 ml-1"
            >
              #{{ usedLabelMap[wb.label]?.join(',') }}
            </span>
          </button>
        </div>

        <!-- Quick question pill bar -->
        <div class="pt-3 border-t border-slate-100">
          <div class="text-xs text-slate-400 mb-2">空位快捷切换</div>
          <div class="flex flex-wrap gap-1.5">
            <button
              v-for="q in item.questions"
              :key="q.id"
              type="button"
              class="px-2.5 py-1 rounded-lg text-xs font-semibold border cursor-pointer transition"
              :class="
                activeQuestionId === q.id
                  ? 'bg-indigo-600 text-white border-indigo-600'
                  : answers[q.id]
                    ? 'bg-indigo-50 text-indigo-700 border-indigo-200'
                    : 'bg-white text-slate-600 border-slate-200'
              "
              @click="activeQuestionId = q.id"
            >
              {{ q.display_no ?? q.order_in_group }}: {{ answers[q.id] || '-' }}
            </button>
          </div>
        </div>
      </div>
    </div>
  </div>
</template>
