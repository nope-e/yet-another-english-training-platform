<script setup lang="ts">
import { computed, nextTick, ref, watch } from 'vue'
import { ElMessage, type ScrollbarInstance } from 'element-plus'
import { Check, CopyDocument, Flag, Search } from '@element-plus/icons-vue'
import type { ExamType, PracticeSessionItem } from '@/types'
import {
  buildCetHierarchy,
  formatGroupNavTitle,
  formatQuestionRange,
  type CetPartKey,
} from '@/utils/cetPaper'

const props = defineProps<{
  items: PracticeSessionItem[]
  examType: ExamType
  mode: 'browse' | 'practice' | 'review'
  activeGroupId?: number | null
  focusedQuestionId?: number | null
  answers?: Record<number, string>
  flaggedIds?: Set<number>
  showAnswers?: boolean
}>()

const emit = defineEmits<{
  (e: 'jump-group', itemId: number): void
  (e: 'jump-question', questionId: number, itemId: number): void
  (e: 'jump-part', partKey: CetPartKey): void
  (e: 'update:showAnswers', val: boolean): void
}>()

const navTab = ref<'groups' | 'questions' | 'answers'>('groups')
const searchKeyword = ref('')
const selectedPart = ref<'all' | CetPartKey>('all')
const scrollbarRef = ref<ScrollbarInstance | null>(null)

function ensureActiveVisibleInNav() {
  const wrap = scrollbarRef.value?.wrapRef
  if (!wrap) return

  let target: HTMLElement | null = null
  if (navTab.value === 'groups') {
    if (props.activeGroupId != null) {
      target = wrap.querySelector<HTMLElement>(`[data-nav-group-id="${props.activeGroupId}"]`)
    }
  } else if (navTab.value === 'questions') {
    if (props.focusedQuestionId != null) {
      target = wrap.querySelector<HTMLElement>(`[data-nav-question-id="${props.focusedQuestionId}"]`)
    }
    if (!target && props.activeGroupId != null) {
      target = wrap.querySelector<HTMLElement>(`[data-nav-sheet-group-id="${props.activeGroupId}"]`)
    }
  } else if (navTab.value === 'answers' && props.activeGroupId != null) {
    target = wrap.querySelector<HTMLElement>(`[data-nav-answer-group-id="${props.activeGroupId}"]`)
  }

  if (!target) return

  const wrapRect = wrap.getBoundingClientRect()
  if (wrapRect.height <= 0) return
  const elRect = target.getBoundingClientRect()
  const pad = 20

  if (elRect.top < wrapRect.top + pad) {
    const delta = elRect.top - (wrapRect.top + pad)
    wrap.scrollTo({ top: Math.max(0, wrap.scrollTop + delta), behavior: 'smooth' })
  } else if (elRect.bottom > wrapRect.bottom - pad) {
    const delta = elRect.bottom - (wrapRect.bottom - pad)
    wrap.scrollTo({ top: wrap.scrollTop + delta, behavior: 'smooth' })
  }
}

watch(
  () => [props.activeGroupId, props.focusedQuestionId, navTab.value],
  () => {
    nextTick(ensureActiveVisibleInNav)
  },
)

const navTabOptions = computed(() =>
  props.mode === 'browse'
    ? [
        { label: '找题组', value: 'groups' },
        { label: '题号', value: 'questions' },
        { label: '答案总览', value: 'answers' },
      ]
    : [
        { label: '快速找题组', value: 'groups' },
        { label: '答题卡', value: 'questions' },
      ],
)

const cetParts = computed(() => buildCetHierarchy(props.items, props.examType))

const totalSlots = computed(() =>
  props.items.reduce((sum, it) => sum + it.questions.length, 0),
)

const answeredSlots = computed(() => {
  if (!props.answers) return 0
  let cnt = 0
  for (const it of props.items) {
    for (const q of it.questions) {
      if (props.answers[q.id]?.trim()) cnt++
    }
  }
  return cnt
})

const progressPercent = computed(() => {
  if (totalSlots.value === 0) return 0
  return Math.round((answeredSlots.value / totalSlots.value) * 100)
})

const liveScoreStats = computed(() => {
  let earned = 0
  let max = 0
  for (const it of props.items) {
    const itemGraded = it.status === 'completed'
    for (const q of it.questions) {
      if (q.question_type === 'subjective') {
        if (q.score != null) {
          earned += q.score
          max += q.weight
        }
      } else if (itemGraded || q.is_correct != null) {
        earned += q.score ?? 0
        max += q.weight
      }
    }
  }
  const percent = max > 0 ? Math.round((earned / max) * 1000) / 10 : 0
  return {
    hasGraded: max > 0,
    percent: Math.min(100, percent),
  }
})

const filteredParts = computed(() => {
  const kw = searchKeyword.value.trim().toLowerCase()
  return cetParts.value
    .filter((p) => selectedPart.value === 'all' || p.key === selectedPart.value)
    .map((p) => {
      const sections = p.sections
        .map((s) => {
          const matchedItems = s.items.filter((it, idx) => {
            if (!kw) return true
            const title = formatGroupNavTitle(it, idx).toLowerCase()
            const range = formatQuestionRange(it).toLowerCase()
            const sub = (it.sub_category || '').toLowerCase()
            const qMatch = it.questions.some((q) => {
              const no = String(q.display_no ?? q.default_no ?? q.order_in_group)
              return no === kw || `q${no}` === kw
            })
            return (
              title.includes(kw) ||
              range.includes(kw) ||
              sub.includes(kw) ||
              p.chineseTitle.includes(kw) ||
              qMatch
            )
          })
          return { ...s, items: matchedItems }
        })
        .filter((s) => s.items.length > 0)
      return { ...p, sections }
    })
    .filter((p) => p.sections.length > 0)
})

function groupAnsweredCount(item: PracticeSessionItem): number {
  if (!props.answers) return 0
  return item.questions.filter((q) => Boolean(props.answers?.[q.id]?.trim())).length
}

function isGroupDone(item: PracticeSessionItem): boolean {
  return (
    item.status === 'completed' ||
    (item.questions.length > 0 && groupAnsweredCount(item) === item.questions.length)
  )
}

function questionChipType(q: PracticeSessionItem['questions'][number]) {
  if (props.mode === 'review') {
    if (q.question_type === 'subjective') return q.score != null ? 'success' : 'warning'
    return q.is_correct ? 'success' : 'danger'
  }
  if (props.mode === 'practice') {
    if (q.question_type === 'subjective' && q.score != null) return 'success'
    if (q.is_correct === true) return 'success'
    if (q.is_correct === false) return 'danger'
    if (props.flaggedIds?.has(q.id)) return 'warning'
    if (props.answers?.[q.id]?.trim()) return 'primary'
  }
  return 'default'
}

function questionShortLabel(item: PracticeSessionItem, q: PracticeSessionItem['questions'][number]) {
  if (item.group_type === 'writing') return '写'
  if (item.group_type === 'translation') return '译'
  return String(q.display_no ?? q.order_in_group)
}

function getWordBankWord(item: PracticeSessionItem, label: string | null): string {
  if (item.group_type !== 'banked_cloze' || !label) return ''
  const wb: { label: string; word: string }[] = item.content?.word_bank || []
  return wb.find((w) => w.label === label)?.word || ''
}

function formatAnswerTooltip(item: PracticeSessionItem, q: PracticeSessionItem['questions'][number]): string {
  const no = q.display_no ?? q.order_in_group
  const ans = q.correct_answer || '暂无'
  const word = getWordBankWord(item, q.correct_answer)
  return word ? `第 ${no} 题：${ans} (${word})（点击跳转）` : `第 ${no} 题：${ans}（点击跳转）`
}

async function copyAllAnswers() {
  const lines: string[] = []
  for (const part of cetParts.value) {
    const partEntries: string[] = []
    for (const sec of part.sections) {
      for (const item of sec.items) {
        if (item.group_type === 'writing' || item.group_type === 'translation') continue
        for (const q of item.questions) {
          if (q.correct_answer) {
            const no = q.display_no ?? q.order_in_group
            const word = getWordBankWord(item, q.correct_answer)
            partEntries.push(word ? `${no}.${q.correct_answer}(${word})` : `${no}.${q.correct_answer}`)
          }
        }
      }
    }
    if (partEntries.length > 0) {
      lines.push(`${part.roman} ${part.chineseTitle}: ${partEntries.join('  ')}`)
    }
  }
  if (lines.length === 0) {
    ElMessage.info('当前试卷暂无可复制的客观题答案')
    return
  }
  try {
    await navigator.clipboard.writeText(lines.join('\n'))
    ElMessage.success('已复制全部客观题答案')
  } catch {
    ElMessage.warning('复制失败，请检查浏览器剪贴板权限')
  }
}
</script>

<template>
  <el-card shadow="never" class="cet-nav-card no-print" body-style="padding: 14px">
    <div class="nav-header">
      <el-segmented
        v-model="navTab"
        size="small"
        block
        :options="navTabOptions"
      />
    </div>

    <!-- Practice completion progress & live score percentage bar -->
    <div v-if="mode === 'practice'" class="nav-progress">
      <div class="nav-progress-row">
        <el-text size="small" type="info">作答进度</el-text>
        <el-text size="small" tag="b" type="primary">
          {{ answeredSlots }} / {{ totalSlots }}
        </el-text>
      </div>
      <el-progress :percentage="progressPercent" :stroke-width="6" :show-text="false" />

      <div class="nav-progress-row" style="margin-top: 8px">
        <el-text size="small" type="info">实时得分率</el-text>
        <el-text
          size="small"
          tag="b"
          :type="
            !liveScoreStats.hasGraded
              ? 'info'
              : liveScoreStats.percent >= 70
                ? 'success'
                : liveScoreStats.percent >= 50
                  ? 'warning'
                  : 'danger'
          "
        >
          {{ liveScoreStats.hasGraded ? `${liveScoreStats.percent}%` : '待判分' }}
        </el-text>
      </div>
      <el-progress
        :percentage="liveScoreStats.percent"
        :stroke-width="6"
        :show-text="false"
        :status="
          !liveScoreStats.hasGraded
            ? ''
            : liveScoreStats.percent >= 70
              ? 'success'
              : liveScoreStats.percent >= 50
                ? 'warning'
                : 'exception'
        "
      />
    </div>

    <!-- Search & Part quick filter -->
    <div class="nav-filters">
      <el-input
        v-model="searchKeyword"
        size="small"
        placeholder="搜题组 / 题号（如 46、长对话）"
        :prefix-icon="Search"
        clearable
      />

      <div class="part-filter-chips">
        <el-check-tag
          :checked="selectedPart === 'all'"
          size="small"
          @change="selectedPart = 'all'"
        >
          全部
        </el-check-tag>
        <el-check-tag
          v-for="p in cetParts"
          :key="p.key"
          :checked="selectedPart === p.key"
          size="small"
          @change="selectedPart = p.key"
        >
          {{ p.chineseTitle }}
        </el-check-tag>
      </div>
    </div>

    <el-divider style="margin: 10px 0" />

    <!-- Scrollable Outline / Question Sheet -->
    <div class="nav-scroll-wrap">
      <el-scrollbar ref="scrollbarRef" class="nav-scroll">
      <!-- Tab 1: Hierarchical Group Finder -->
      <div v-if="navTab === 'groups'" class="group-outline">
        <div v-for="part in filteredParts" :key="part.key" class="outline-part">
          <div class="outline-part-title" @click="emit('jump-part', part.key)">
            <span>{{ part.roman }} · {{ part.chineseTitle }}</span>
            <el-tag size="small" type="info" effect="plain">{{ part.items.length }} 组</el-tag>
          </div>

          <div
            v-for="sec in part.sections"
            :key="sec.key"
            class="outline-section"
          >
            <div v-if="sec.sectionLabel" class="outline-sec-label">
              {{ sec.sectionLabel }} · {{ sec.subLabel }}
            </div>

            <div
              v-for="(item, idx) in sec.items"
              :key="item.item_id"
              :data-nav-group-id="item.item_id"
              class="outline-group-item"
              :class="{
                'is-active': activeGroupId === item.item_id,
                'is-done': mode === 'practice' && isGroupDone(item),
              }"
              @click="emit('jump-group', item.item_id)"
            >
              <div class="group-item-left">
                <el-tag
                  size="small"
                  :type="activeGroupId === item.item_id ? 'primary' : 'info'"
                  :effect="activeGroupId === item.item_id ? 'dark' : 'plain'"
                  class="range-tag"
                >
                  {{ formatQuestionRange(item) }}
                </el-tag>
                <span class="group-item-title">{{ formatGroupNavTitle(item, idx) }}</span>
              </div>

              <div class="group-item-right">
                <template v-if="mode === 'practice'">
                  <el-icon v-if="isGroupDone(item)" color="var(--el-color-success)">
                    <Check />
                  </el-icon>
                  <el-text v-else size="small" type="info">
                    {{ groupAnsweredCount(item) }}/{{ item.questions.length }}
                  </el-text>
                </template>
              </div>
            </div>
          </div>
        </div>

        <el-empty
          v-if="filteredParts.length === 0"
          description="未找到匹配的题组"
          :image-size="48"
        />
      </div>

      <!-- Tab 2: Question Number Grid / Answer Sheet -->
      <div v-else-if="navTab === 'questions'" class="question-sheet">
        <div v-if="mode === 'practice'" class="sheet-legend">
          <el-tag size="small" type="primary" effect="dark">已答</el-tag>
          <el-tag size="small" type="info" effect="plain">未答</el-tag>
          <el-tag size="small" type="warning" effect="dark">存疑</el-tag>
        </div>
        <div v-else-if="mode === 'review'" class="sheet-legend">
          <el-tag size="small" type="success" effect="dark">答对</el-tag>
          <el-tag size="small" type="danger" effect="dark">答错</el-tag>
          <el-tag size="small" type="warning" effect="plain">待自评</el-tag>
        </div>

        <div v-for="part in filteredParts" :key="part.key" class="sheet-part">
          <div class="sheet-part-title">{{ part.roman }} {{ part.chineseTitle }}</div>
          <div
            v-for="sec in part.sections"
            :key="sec.key"
            class="sheet-sec"
          >
            <div
              v-for="(item, idx) in sec.items"
              :key="item.item_id"
              :data-nav-sheet-group-id="item.item_id"
              class="sheet-group"
            >
              <div class="sheet-group-label" @click="emit('jump-group', item.item_id)">
                {{ formatGroupNavTitle(item, idx) }}
              </div>
              <div class="sheet-grid">
                <el-button
                  v-for="q in item.questions"
                  :key="q.id"
                  :data-nav-question-id="q.id"
                  size="small"
                  :type="questionChipType(q)"
                  :plain="
                    mode === 'browse' ||
                    (mode === 'practice' &&
                      q.is_correct == null &&
                      !(q.question_type === 'subjective' && q.score != null) &&
                      !answers?.[q.id]?.trim() &&
                      !flaggedIds?.has(q.id))
                  "
                  class="sheet-q-btn"
                  :class="{ 'is-focused': mode === 'practice' && focusedQuestionId === q.id }"
                  @click="emit('jump-question', q.id, item.item_id)"
                >
                  <el-icon v-if="mode === 'practice' && flaggedIds?.has(q.id)" :size="11" style="margin-right: 1px">
                    <Flag />
                  </el-icon>
                  {{ questionShortLabel(item, q) }}
                </el-button>
              </div>
            </div>
          </div>
        </div>
      </div>

      <!-- Tab 3: Answer Overview (Browse Mode) -->
      <div v-else class="answer-overview">
        <div class="answer-overview-toolbar">
          <div class="answer-sync-switch">
            <el-text size="small" type="info">卷面显示答案</el-text>
            <el-switch
              :model-value="Boolean(showAnswers)"
              size="small"
              @change="(val: string | number | boolean) => emit('update:showAnswers', Boolean(val))"
            />
          </div>
          <el-button
            size="small"
            type="primary"
            link
            :icon="CopyDocument"
            @click="copyAllAnswers"
          >
            复制
          </el-button>
        </div>

        <div v-for="part in filteredParts" :key="part.key" class="sheet-part">
          <div class="sheet-part-title" @click="emit('jump-part', part.key)">
            {{ part.roman }} {{ part.chineseTitle }}
          </div>
          <div v-for="sec in part.sections" :key="sec.key" class="sheet-sec">
            <div
              v-for="(item, idx) in sec.items"
              :key="item.item_id"
              :data-nav-answer-group-id="item.item_id"
              class="sheet-group"
            >
              <div class="sheet-group-label" @click="emit('jump-group', item.item_id)">
                {{ formatGroupNavTitle(item, idx) }}
              </div>

              <div
                v-if="item.group_type === 'writing' || item.group_type === 'translation'"
                class="answer-subjective-row"
                @click="emit('jump-group', item.item_id)"
              >
                <span>
                  {{
                    item.questions[0]?.reference_answer
                      ? `查看参考${item.group_type === 'writing' ? '范文' : '译文'}`
                      : '主观开放题（无固定答案）'
                  }}
                </span>
              </div>

              <div v-else class="answer-key-grid">
                <button
                  v-for="q in item.questions"
                  :key="q.id"
                  type="button"
                  class="answer-key-chip"
                  :title="formatAnswerTooltip(item, q)"
                  @click="emit('jump-question', q.id, item.item_id)"
                >
                  <span class="ans-no">{{ q.display_no ?? q.order_in_group }}</span>
                  <span class="ans-val">{{ q.correct_answer || '-' }}</span>
                </button>
              </div>
            </div>
          </div>
        </div>

        <el-empty
          v-if="filteredParts.length === 0"
          description="未找到匹配的题目答案"
          :image-size="48"
        />
      </div>
      </el-scrollbar>
    </div>
  </el-card>
</template>

<style scoped>
.cet-nav-card {
  border-radius: 8px;
}

.cet-nav-card :deep(.el-card__body) {
  display: flex;
  flex-direction: column;
  max-height: calc(100vh - 116px);
  box-sizing: border-box;
  overflow: hidden;
}

.nav-header {
  margin-bottom: 10px;
}

.nav-progress {
  margin-bottom: 10px;
}

.nav-progress-row {
  display: flex;
  justify-content: space-between;
  margin-bottom: 4px;
}

.nav-filters {
  display: flex;
  flex-direction: column;
  gap: 8px;
}

.part-filter-chips {
  display: flex;
  flex-wrap: wrap;
  gap: 4px;
}

.nav-scroll-wrap {
  display: flex;
  flex-direction: column;
  flex: 1;
  min-height: 0;
  overflow: hidden;
}

.nav-scroll {
  display: flex;
  flex-direction: column;
  flex: 1;
  min-height: 0;
}

.nav-scroll :deep(.el-scrollbar__wrap) {
  flex: 1;
  min-height: 0;
  overflow-y: auto;
  overscroll-behavior: contain;
}

.group-outline {
  display: flex;
  flex-direction: column;
  gap: 12px;
  padding-right: 4px;
}

.outline-part-title {
  display: flex;
  align-items: center;
  justify-content: space-between;
  font-size: 12.5px;
  font-weight: 700;
  color: var(--el-text-color-primary);
  padding: 4px 6px;
  border-radius: 5px;
  cursor: pointer;
}

.outline-part-title:hover {
  background-color: var(--el-fill-color-light);
}

.outline-sec-label {
  font-size: 11.5px;
  color: var(--el-text-color-secondary);
  padding: 4px 8px 2px;
}

.outline-group-item {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 6px;
  padding: 6px 8px;
  border-radius: 6px;
  cursor: pointer;
  transition: all 0.15s;
  border: 1px solid transparent;
  margin-bottom: 2px;
}

.outline-group-item:hover {
  background-color: var(--el-fill-color-light);
}

.outline-group-item.is-active {
  background-color: var(--el-color-primary-light-9);
  border-color: var(--el-color-primary-light-5);
}

.outline-group-item.is-done:not(.is-active) {
  background-color: var(--el-color-success-light-9);
}

.group-item-left {
  display: flex;
  align-items: center;
  gap: 6px;
  min-width: 0;
  flex: 1;
}

.range-tag {
  flex-shrink: 0;
  font-family: ui-monospace, SFMono-Regular, Menlo, monospace;
}

.group-item-title {
  font-size: 12.5px;
  color: var(--el-text-color-primary);
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.group-item-right {
  flex-shrink: 0;
  display: flex;
  align-items: center;
}

.question-sheet {
  display: flex;
  flex-direction: column;
  gap: 12px;
  padding-right: 4px;
}

.sheet-legend {
  display: flex;
  gap: 6px;
}

.sheet-part-title {
  font-size: 12.5px;
  font-weight: 700;
  color: var(--el-text-color-primary);
  margin-bottom: 6px;
}

.sheet-group {
  margin-bottom: 8px;
}

.sheet-group-label {
  font-size: 11.5px;
  color: var(--el-text-color-secondary);
  margin-bottom: 4px;
  cursor: pointer;
}

.sheet-group-label:hover {
  color: var(--el-color-primary);
}

.sheet-grid {
  display: flex;
  flex-wrap: wrap;
  gap: 5px;
}

.sheet-q-btn {
  min-width: 34px;
  padding: 0 6px;
  margin-left: 0 !important;
}

.sheet-q-btn.is-focused {
  box-shadow: 0 0 0 2px var(--el-color-primary);
  font-weight: 700;
}

.answer-overview {
  display: flex;
  flex-direction: column;
  gap: 12px;
  padding-right: 4px;
}

.answer-overview-toolbar {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 8px;
  padding: 6px 8px;
  border-radius: 6px;
  background-color: var(--el-fill-color-lighter);
  border: 1px solid var(--el-border-color-lighter);
}

.answer-sync-switch {
  display: flex;
  align-items: center;
  gap: 6px;
}

.answer-key-grid {
  display: grid;
  grid-template-columns: repeat(3, minmax(0, 1fr));
  gap: 5px;
}

.answer-key-chip {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 4px;
  padding: 4px 7px;
  border-radius: 5px;
  border: 1px solid var(--el-border-color-lighter);
  background-color: var(--el-fill-color-blank);
  cursor: pointer;
  transition: all 0.15s;
  font-family: ui-monospace, SFMono-Regular, Menlo, monospace;
  font-size: 12px;
  line-height: 1.2;
}

.answer-key-chip:hover {
  border-color: var(--el-color-success);
  background-color: var(--el-color-success-light-9);
}

.ans-no {
  color: var(--el-text-color-secondary);
  font-size: 11.5px;
}

.ans-val {
  font-weight: 700;
  color: var(--el-color-success-dark-2);
}

.answer-subjective-row {
  padding: 6px 8px;
  border-radius: 5px;
  border: 1px dashed var(--el-border-color);
  background-color: var(--el-fill-color-lighter);
  font-size: 12px;
  color: var(--el-text-color-secondary);
  cursor: pointer;
  transition: all 0.15s;
}

.answer-subjective-row:hover {
  border-color: var(--el-color-primary-light-5);
  color: var(--el-color-primary);
}
</style>
