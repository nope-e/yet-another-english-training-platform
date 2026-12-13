<script setup lang="ts">
import { computed, onBeforeUnmount, onMounted, ref } from 'vue'
import type { PracticeQuestion, PracticeSessionItem } from '@/types'
import CetFloatingWordBank, { type WordBankEntry } from './CetFloatingWordBank.vue'

const props = withDefaults(
  defineProps<{
    item: PracticeSessionItem
    mode: 'browse' | 'practice' | 'review'
    answers?: Record<number, string>
    showAnswers?: boolean
    showAnswersInPrint?: boolean
    focusedQuestionId?: number | null
    autoNext?: boolean
    isActiveGroup?: boolean
  }>(),
  {
    isActiveGroup: true,
  },
)

const emit = defineEmits<{
  (e: 'answer', questionId: number, val: string): void
  (e: 'attempt-answer'): void
  (e: 'focus-question', questionId: number): void
}>()

const rootRef = ref<HTMLElement | null>(null)
const isSectionVisible = ref(false)
const wbCollapsed = ref(false)
let sectionObserver: IntersectionObserver | null = null

const floatingVisible = computed(() => isSectionVisible.value && props.isActiveGroup !== false)

function handleToggleWordBankEvent(e: Event) {
  const detail = (e as CustomEvent<{ itemId?: number }>).detail
  if (detail?.itemId != null && detail.itemId !== props.item.item_id) return
  wbCollapsed.value = !wbCollapsed.value
}

onMounted(() => {
  if (rootRef.value) {
    sectionObserver = new IntersectionObserver(
      (entries) => {
        isSectionVisible.value = entries.some((entry) => entry.isIntersecting)
      },
      { threshold: 0 },
    )
    sectionObserver.observe(rootRef.value)
  }
  window.addEventListener('cet-toggle-word-bank', handleToggleWordBankEvent)
})

onBeforeUnmount(() => {
  sectionObserver?.disconnect()
  sectionObserver = null
  window.removeEventListener('cet-toggle-word-bank', handleToggleWordBankEvent)
})

const activeQuestionId = computed<number | null>(() => {
  if (props.mode !== 'practice') return null
  if (
    props.focusedQuestionId != null &&
    props.item.questions.some((q) => q.id === props.focusedQuestionId)
  ) {
    return props.focusedQuestionId
  }
  return null
})

const activeQuestionNo = computed<number | null>(() => {
  if (activeQuestionId.value == null) return null
  const q = props.item.questions.find((item) => item.id === activeQuestionId.value)
  return q ? (q.display_no ?? q.order_in_group) : null
})

const activeAnswerLabel = computed<string | null>(() => {
  if (activeQuestionId.value == null) return null
  return props.answers?.[activeQuestionId.value] || null
})

const answeredCount = computed(() => {
  if (!props.answers) return 0
  return props.item.questions.filter((q) => Boolean(props.answers?.[q.id])).length
})

const wordBank = computed<WordBankEntry[]>(() => props.item.content?.word_bank || [])
const wordByLabel = computed(() => {
  const m: Record<string, string> = {}
  for (const wb of wordBank.value) {
    m[wb.label] = wb.word
  }
  return m
})

const questionByDefaultNo = computed(() => {
  const m: Record<number, PracticeQuestion> = {}
  for (const q of props.item.questions) {
    if (q.default_no != null) {
      m[q.default_no] = q
    }
  }
  return m
})

const usedLabelMap = computed(() => {
  const m: Record<string, number[]> = {}
  if (!props.answers) return m
  for (const q of props.item.questions) {
    const chosen = props.answers[q.id]
    if (chosen) {
      if (!m[chosen]) m[chosen] = []
      m[chosen].push(q.display_no ?? q.order_in_group)
    }
  }
  return m
})

const correctLabelMap = computed(() => {
  const m: Record<string, number[]> = {}
  for (const q of props.item.questions) {
    const ans = q.correct_answer
    if (ans) {
      if (!m[ans]) m[ans] = []
      m[ans].push(q.display_no ?? q.order_in_group)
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

function handleBlankClick(qId: number) {
  if (props.mode === 'browse') {
    emit('attempt-answer')
    return
  }
  if (props.mode === 'practice') {
    emit('focus-question', qId)
  }
}

function selectWord(label: string) {
  if (props.mode === 'browse') {
    emit('attempt-answer')
    return
  }
  if (props.mode !== 'practice') return
  const targetId =
    activeQuestionId.value ??
    props.item.questions.find((q) => !props.answers?.[q.id])?.id ??
    props.item.questions[0]?.id
  if (!targetId) return
  emit('focus-question', targetId)
  if (props.answers?.[targetId] === label) {
    emit('answer', targetId, '')
    return
  }

  let clearedId: number | null = null
  for (const q of props.item.questions) {
    if (q.id !== targetId && props.answers?.[q.id] === label) {
      clearedId = q.id
      emit('answer', q.id, '')
    }
  }
  emit('answer', targetId, label)

  if (props.autoNext !== false) {
    // Auto-advance to next unanswered blank (or next blank)
    const curIdx = props.item.questions.findIndex((q) => q.id === targetId)
    const next =
      props.item.questions
        .slice(curIdx + 1)
        .find((q) => q.id === clearedId || !props.answers?.[q.id]) ||
      props.item.questions[curIdx + 1]
    if (next) {
      emit('focus-question', next.id)
    }
  }
}
</script>

<template>
  <div ref="rootRef" class="cet-banked-cloze">
    <!-- Continuous CET Passage with authentic underlined numbered blanks -->
    <div class="cet-passage-body">
      <p v-for="(segs, pIdx) in parsedParagraphs" :key="pIdx" class="cet-para">
        <template v-for="(seg, sIdx) in segs" :key="sIdx">
          <span v-if="seg.type === 'text'">{{ seg.text }}</span>
          <span
            v-else-if="seg.question"
            :id="`cet-q-${seg.question.id}`"
            class="cet-inline-blank"
            :class="{
              'is-active': mode === 'practice' && activeQuestionId === seg.question.id,
              'is-filled': mode === 'practice' && Boolean(answers?.[seg.question.id]),
              'is-correct':
                (mode === 'review' && seg.question.is_correct === true) ||
                (mode === 'browse' && showAnswers && Boolean(seg.question.correct_answer)),
              'is-wrong': mode === 'review' && seg.question.is_correct === false,
            }"
            @click="handleBlankClick(seg.question.id)"
          >
            <span class="blank-no">{{ seg.question.display_no ?? seg.question.order_in_group }}</span>
            <template v-if="mode === 'practice' && answers?.[seg.question.id]">
              <span class="blank-val" :class="{ 'no-print': showAnswersInPrint === false }">
                {{ answers[seg.question.id] }}. {{ wordByLabel[answers[seg.question.id]!] || '' }}
              </span>
            </template>
            <template v-else-if="mode === 'browse' && showAnswers && seg.question.correct_answer">
              <span class="blank-val" :class="{ 'no-print': showAnswersInPrint === false }">
                {{ seg.question.correct_answer }}. {{ wordByLabel[seg.question.correct_answer] || '' }}
              </span>
            </template>
            <template v-else-if="mode === 'review'">
              <span class="blank-val" :class="{ 'no-print': showAnswersInPrint === false }">
                {{ answers?.[seg.question.id] || '未填' }}
              </span>
              <span
                v-if="!seg.question.is_correct && seg.question.correct_answer"
                class="blank-key"
                :class="{ 'no-print': showAnswersInPrint === false }"
              >
                (正解 {{ seg.question.correct_answer }}. {{ wordByLabel[seg.question.correct_answer] || '' }})
              </span>
            </template>
          </span>
        </template>
      </p>
    </div>

    <!-- Practice helper bar (hidden in browse & print) -->
    <div v-if="mode === 'practice'" class="cet-cloze-helper no-print">
      <el-space wrap :size="8">
        <el-text size="small" type="primary" tag="b">
          <template v-if="activeQuestionId != null">
            当前焦点：第
            {{
              item.questions.find((q) => q.id === activeQuestionId)?.display_no ??
              item.questions.find((q) => q.id === activeQuestionId)?.order_in_group ??
              '-'
            }}
            空（点击词库或按 A–O 键填入）
          </template>
          <template v-else>
            点击空白处或题号定位焦点（支持直接按 A–O 键填入）
          </template>
        </el-text>
        <el-button-group size="small">
          <el-button
            v-for="q in item.questions"
            :key="q.id"
            :type="
              activeQuestionId === q.id
                ? 'primary'
                : answers?.[q.id]
                  ? 'success'
                  : 'default'
            "
            :plain="activeQuestionId !== q.id"
            @click="emit('focus-question', q.id)"
          >
            {{ q.display_no ?? q.order_in_group }}:{{ answers?.[q.id] || '-' }}
          </el-button>
        </el-button-group>
      </el-space>
    </div>

    <!-- Authentic CET Bordered 2-Column Vertical-First A–O Word Bank Box (Print / PDF only) -->
    <div :id="`cet-wb-${item.item_id}`" class="cet-word-bank-box">
      <div class="cet-word-bank-grid">
        <div
          v-for="wb in wordBank"
          :key="wb.label"
          class="cet-wb-cell"
          :class="{
            'is-clickable': mode === 'practice',
            'is-used':
              mode === 'practice' &&
              showAnswersInPrint !== false &&
              Boolean(usedLabelMap[wb.label]?.length),
          }"
          @click="selectWord(wb.label)"
        >
          <span class="wb-label">{{ wb.label }})</span>
          <span class="wb-word">{{ wb.word }}</span>
          <el-tag
            v-if="mode === 'practice' && usedLabelMap[wb.label]?.length"
            size="small"
            type="info"
            effect="plain"
            class="wb-used-tag no-print"
          >
            #{{ usedLabelMap[wb.label]?.join(',') }}
          </el-tag>
          <el-tag
            v-else-if="mode === 'browse' && showAnswers && correctLabelMap[wb.label]?.length"
            size="small"
            type="success"
            effect="light"
            class="wb-used-tag"
            :class="{ 'no-print': showAnswersInPrint === false }"
          >
            #{{ correctLabelMap[wb.label]?.join(',') }}
          </el-tag>
        </div>
      </div>
    </div>

    <!-- Compact Floating Word Bank Card (Web only, hidden in Print / PDF) -->
    <CetFloatingWordBank
      v-model:collapsed="wbCollapsed"
      :visible="floatingVisible"
      :mode="mode"
      :word-bank="wordBank"
      :active-question-no="activeQuestionNo"
      :active-answer-label="activeAnswerLabel"
      :answered-count="answeredCount"
      :total-count="item.questions.length"
      :used-label-map="usedLabelMap"
      :correct-label-map="correctLabelMap"
      :show-answers="showAnswers"
      @select="selectWord"
    />
  </div>
</template>

<style scoped>
.cet-banked-cloze {
  margin-bottom: 20px;
}

.cet-passage-body {
  font-family: 'Times New Roman', Georgia, serif;
  font-size: 15.5px;
  line-height: 1.9;
  color: var(--cet-paper-ink-soft);
  text-align: justify;
}

.cet-para {
  text-indent: 2em;
  margin: 0 0 12px;
}

.cet-inline-blank {
  display: inline-flex;
  align-items: baseline;
  gap: 4px;
  min-width: 66px;
  justify-content: center;
  text-indent: 0;
  text-align: center;
  border-bottom: 1.5px solid var(--cet-paper-rule);
  padding: 0 6px;
  margin: 0 4px;
  font-family: 'Times New Roman', Georgia, serif;
  font-size: 14.5px;
  line-height: 1.35;
  cursor: pointer;
  transition: all 0.15s;
  scroll-margin-top: 90px;
}

.blank-no {
  font-weight: 700;
  color: var(--cet-paper-ink);
}

.cet-inline-blank.is-filled {
  background-color: var(--el-color-primary-light-9);
  border-bottom-color: var(--el-color-primary);
  color: var(--el-color-primary-dark-2);
  border-radius: 4px;
}

.cet-inline-blank.is-active {
  background-color: var(--el-color-primary);
  color: #fff;
  border-bottom-color: var(--el-color-primary);
  border-radius: 4px;
  box-shadow: 0 0 0 2.5px var(--el-color-primary-light-7);
}

.cet-inline-blank.is-active .blank-no {
  color: #fff;
}

.cet-inline-blank.is-correct {
  background-color: var(--el-color-success-light-9);
  border-bottom-color: var(--el-color-success);
  color: var(--el-color-success-dark-2);
  border-radius: 4px;
}

.cet-inline-blank.is-wrong {
  background-color: var(--el-color-danger-light-9);
  border-bottom-color: var(--el-color-danger);
  color: var(--el-color-danger-dark-2);
  border-radius: 4px;
}

.blank-val {
  font-weight: 600;
}

.blank-key {
  color: var(--el-color-success-dark-2);
  font-size: 12.5px;
  font-weight: 600;
}

.cet-cloze-helper {
  margin: 12px 0;
  padding: 10px 12px;
  background-color: var(--el-fill-color-lighter);
  border-radius: 6px;
  border: 1px solid var(--el-border-color-lighter);
}

.cet-word-bank-box {
  display: none;
  margin-top: 16px;
  border: 1px solid var(--cet-paper-rule);
  padding: 12px 18px;
  background-color: var(--cet-wb-bg);
  break-inside: avoid;
  scroll-margin-top: 96px;
}

.cet-word-bank-grid {
  display: grid;
  grid-template-columns: repeat(2, minmax(0, 1fr));
  grid-template-rows: repeat(8, auto);
  grid-auto-flow: column;
  gap: 4px 28px;
}

.cet-wb-cell {
  font-family: 'Times New Roman', Georgia, serif;
  font-size: 15px;
  line-height: 1.6;
  color: var(--cet-paper-ink);
  display: flex;
  align-items: center;
  gap: 6px;
  padding: 3px 6px;
  border-radius: 4px;
  transition: background-color 0.15s;
}

.cet-wb-cell.is-clickable {
  cursor: pointer;
}

.cet-wb-cell.is-clickable:hover {
  background-color: var(--el-color-primary-light-9);
}

.cet-wb-cell.is-used {
  color: var(--el-text-color-placeholder);
}

.cet-wb-cell.is-used .wb-word {
  text-decoration: line-through;
}

.wb-label {
  font-weight: 700;
  min-width: 22px;
}

.wb-used-tag {
  margin-left: auto;
}

@media (max-width: 640px) {
  .cet-word-bank-grid {
    grid-template-columns: 1fr;
    grid-template-rows: auto;
    grid-auto-flow: row;
  }
}

@media print {
  .cet-inline-blank {
    background: transparent !important;
    color: #111 !important;
    border-bottom-color: #111 !important;
    box-shadow: none !important;
  }

  .cet-word-bank-box {
    display: block !important;
    border-color: #111 !important;
  }
}
</style>
