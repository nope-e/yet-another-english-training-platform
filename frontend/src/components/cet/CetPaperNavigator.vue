<script setup lang="ts">
import { computed, ref } from 'vue'
import { Check, Flag, Search } from '@element-plus/icons-vue'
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
  answers?: Record<number, string>
  flaggedIds?: Set<number>
}>()

const emit = defineEmits<{
  (e: 'jump-group', itemId: number): void
  (e: 'jump-question', questionId: number, itemId: number): void
  (e: 'jump-part', partKey: CetPartKey): void
}>()

const navTab = ref<'groups' | 'questions'>('groups')
const searchKeyword = ref('')
const selectedPart = ref<'all' | CetPartKey>('all')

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
</script>

<template>
  <el-card shadow="never" class="cet-nav-card no-print" body-style="padding: 14px">
    <div class="nav-header">
      <el-segmented
        v-model="navTab"
        size="small"
        block
        :options="[
          { label: '快速找题组', value: 'groups' },
          { label: mode === 'browse' ? '题号索引' : '答题卡', value: 'questions' },
        ]"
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
      <el-scrollbar class="nav-scroll">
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
      <div v-else class="question-sheet">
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
            <div v-for="(item, idx) in sec.items" :key="item.item_id" class="sheet-group">
              <div class="sheet-group-label" @click="emit('jump-group', item.item_id)">
                {{ formatGroupNavTitle(item, idx) }}
              </div>
              <div class="sheet-grid">
                <el-button
                  v-for="q in item.questions"
                  :key="q.id"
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
</style>
