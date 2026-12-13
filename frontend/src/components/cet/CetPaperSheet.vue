<script setup lang="ts">
import { computed, nextTick, onBeforeUnmount, onMounted, ref, watch } from 'vue'
import { Headset, VideoPlay } from '@element-plus/icons-vue'
import type { ExamType, PracticeQuestion, PracticeSessionItem, SessionDetail } from '@/types'
import { buildCetHierarchy, type CetPartNode, type CetPrintOptions } from '@/utils/cetPaper'
import { usePaperZoomStore } from '@/stores/paperZoom'
import CetSubjectiveSection from './CetSubjectiveSection.vue'
import CetListeningSection from './CetListeningSection.vue'
import CetBankedClozeSection from './CetBankedClozeSection.vue'
import CetLongReadingSection from './CetLongReadingSection.vue'
import CetCarefulReadingSection from './CetCarefulReadingSection.vue'
import CetInkOverlay from './CetInkOverlay.vue'

const props = defineProps<{
  title: string
  examType: ExamType
  year?: number | null
  month?: number | null
  setNumber?: number | null
  timeLimitSec?: number | null
  items: PracticeSessionItem[]
  mode: 'browse' | 'practice' | 'review'
  sessionId?: number
  answers?: Record<number, string>
  flaggedIds?: Set<number>
  strictMock?: boolean
  showListeningStems?: boolean
  showAnswers?: boolean
  printOptions?: CetPrintOptions
  activeAudioItemId?: number | null
  activeAudioSec?: number
  allowGroupSubmit?: boolean
  submittingItemId?: number | null
  zoom?: number
  inkKey?: string
  focusedQuestionId?: number | null
  autoNext?: boolean
}>()

const emit = defineEmits<{
  (e: 'answer', questionId: number, val: string): void
  (e: 'toggle-flag', questionId: number): void
  (e: 'toggle-bookmark', question: PracticeQuestion): void
  (e: 'toggle-wrong-book', question: PracticeQuestion): void
  (e: 'graded', updated: SessionDetail): void
  (e: 'attempt-answer'): void
  (e: 'active-group-change', itemId: number): void
  (e: 'play-audio', payload: { item: PracticeSessionItem; start: number; end?: number | null }): void
  (e: 'play-full-audio', item: PracticeSessionItem): void
  (e: 'listening-visible-change', visible: boolean): void
  (e: 'submit-group', itemId: number): void
  (e: 'focus-question', questionId: number): void
}>()

function resolveItemMode(item: PracticeSessionItem): 'browse' | 'practice' | 'review' {
  if (props.mode === 'practice' && item.status === 'completed') {
    return 'review'
  }
  return props.mode
}

const cetParts = computed(() => buildCetHierarchy(props.items, props.examType))

const bandText = computed(() =>
  props.examType === 'cet6' ? '— Band Six —' : '— Band Four —',
)

const totalMinutes = computed(() =>
  props.timeLimitSec ? Math.round(props.timeLimitSec / 60) : props.examType === 'cet6' ? 130 : 125,
)

const paperZoomStore = usePaperZoomStore()

const effectiveZoom = computed(() => props.zoom ?? paperZoomStore.zoomScale)

function handleWheelZoom(e: WheelEvent) {
  if (!(e.ctrlKey || e.metaKey) || props.zoom !== undefined) return
  e.preventDefault()
  paperZoomStore.zoomByWheelDelta(e.deltaY, e.deltaMode)
}

const effectiveShowListeningStems = computed(() => {
  return Boolean(props.showListeningStems || props.printOptions?.includeListeningStems)
})

const effectiveShowAnswersInPrint = computed(() => {
  if (props.mode === 'practice') {
    return props.printOptions?.includePracticeProgress ?? false
  }
  return props.printOptions?.includeAnswersInReport ?? true
})

const sheetRef = ref<HTMLElement | null>(null)
const currentActiveGroupId = ref<number | null>(null)
let listeningObserver: IntersectionObserver | null = null
let scrollRafId: number | null = null
let lastEmittedGroupId: number | null = null

function getPartAudioItem(part: CetPartNode): PracticeSessionItem | null {
  return part.items.find((i) => i.group_type === 'listening' && Boolean(i.audio_url)) ?? null
}

function resolveActiveGroupId(): number | null {
  const root = sheetRef.value
  if (!root) return null

  const headerBottom = 104
  const viewH = window.innerHeight

  // In practice mode, if the focused question is comfortably visible in the viewport,
  // keep the top context bar aligned with its group (prevents adjacent short groups from fighting).
  if (props.mode === 'practice' && props.focusedQuestionId != null) {
    const focusedEl = document.getElementById(`cet-q-${props.focusedQuestionId}`)
    if (focusedEl) {
      const qRect = focusedEl.getBoundingClientRect()
      if (qRect.bottom > headerBottom && qRect.top < viewH - 40) {
        const groupEl = focusedEl.closest<HTMLElement>('[data-cet-group-id]')
        if (groupEl) {
          const gid = Number(groupEl.getAttribute('data-cet-group-id'))
          if (Number.isFinite(gid)) return gid
        }
      }
    }
  }

  const nodes = Array.from(root.querySelectorAll<HTMLElement>('[data-cet-group-id]'))
  if (nodes.length === 0) return null

  const rects = nodes
    .map((el) => ({
      id: Number(el.getAttribute('data-cet-group-id')),
      rect: el.getBoundingClientRect(),
    }))
    .filter((entry) => Number.isFinite(entry.id))

  if (rects.length === 0) return null

  // At the very top of the paper
  if (rects[0]!.rect.top >= headerBottom) {
    return rects[0]!.id
  }

  // At the very bottom of the page: pick the last visible group
  const scrollBottom = window.scrollY + viewH
  const docHeight = document.documentElement.scrollHeight
  if (docHeight > viewH && scrollBottom >= docHeight - 24) {
    for (let i = rects.length - 1; i >= 0; i--) {
      if (rects[i]!.rect.top < viewH) {
        return rects[i]!.id
      }
    }
  }

  // Reading anchor line: upper quarter below the sticky header & sub-bar
  const anchorY = headerBottom + Math.min(140, Math.max(48, (viewH - headerBottom) * 0.25))

  let bestId = rects[0]!.id
  let bestDist = Infinity

  for (const { id, rect } of rects) {
    if (rect.top <= anchorY && rect.bottom >= anchorY) {
      return id
    }
    const dist = Math.min(Math.abs(rect.top - anchorY), Math.abs(rect.bottom - anchorY))
    if (dist < bestDist) {
      bestDist = dist
      bestId = id
    }
  }

  return bestId
}

function updateActiveGroup() {
  const id = resolveActiveGroupId()
  if (id != null && id !== lastEmittedGroupId) {
    lastEmittedGroupId = id
    currentActiveGroupId.value = id
    emit('active-group-change', id)
  }
}

function scheduleActiveGroupUpdate() {
  if (scrollRafId != null) return
  scrollRafId = window.requestAnimationFrame(() => {
    scrollRafId = null
    updateActiveGroup()
  })
}

function setupScrollSpy() {
  if (listeningObserver) {
    listeningObserver.disconnect()
    listeningObserver = null
  }

  lastEmittedGroupId = null
  updateActiveGroup()

  const root = sheetRef.value ?? document
  const listeningNodes = root.querySelectorAll<HTMLElement>('[data-cet-part-key="listening"]')
  if (listeningNodes.length === 0) {
    emit('listening-visible-change', false)
    return
  }

  const visibleListeningEls = new Set<Element>()
  listeningObserver = new IntersectionObserver(
    (entries) => {
      for (const entry of entries) {
        if (entry.isIntersecting) {
          visibleListeningEls.add(entry.target)
        } else {
          visibleListeningEls.delete(entry.target)
        }
      }
      emit('listening-visible-change', visibleListeningEls.size > 0)
    },
    { threshold: 0 },
  )

  listeningNodes.forEach((el) => listeningObserver?.observe(el))
}

onMounted(() => {
  window.addEventListener('scroll', scheduleActiveGroupUpdate, { passive: true })
  window.addEventListener('resize', scheduleActiveGroupUpdate, { passive: true })
  nextTick(setupScrollSpy)
})

watch(
  () => props.items.map((i) => i.item_id).join(','),
  () => {
    nextTick(setupScrollSpy)
  },
)

watch(
  () => [props.focusedQuestionId, effectiveZoom.value],
  () => {
    nextTick(scheduleActiveGroupUpdate)
  },
)

onBeforeUnmount(() => {
  window.removeEventListener('scroll', scheduleActiveGroupUpdate)
  window.removeEventListener('resize', scheduleActiveGroupUpdate)
  if (scrollRafId != null) {
    window.cancelAnimationFrame(scrollRafId)
    scrollRafId = null
  }
  listeningObserver?.disconnect()
})
</script>

<template>
  <article
    ref="sheetRef"
    class="cet-paper-sheet"
    :class="{
      'cet-page-break-parts': printOptions?.pageBreakByPart,
      'is-zoomed': effectiveZoom !== 1,
    }"
    :style="{ zoom: effectiveZoom }"
    @wheel="handleWheelZoom"
  >
    <!-- Authentic Official CET Exam Masthead -->
    <header class="cet-masthead">
      <div class="cet-masthead-top">
        <span>全国大学英语{{ examType === 'cet6' ? '六' : '四' }}级考试真题试卷</span>
        <span>{{ examType.toUpperCase() }}{{ setNumber ? ` · SET ${setNumber}` : '' }}</span>
      </div>

      <h1 class="cet-main-title">{{ title }}</h1>
      <div class="cet-english-subtitle">COLLEGE ENGLISH TEST</div>
      <div class="cet-band-subtitle">{{ bandText }}</div>

      <div class="cet-double-rule" />

      <div class="cet-exam-meta-bar">
        <span>Time Limit: <strong>{{ totalMinutes }} minutes</strong></span>
        <span>Part I Writing (30 min)</span>
        <span>Part II Listening ({{ examType === 'cet6' ? 30 : 25 }} min)</span>
        <span>Part III Reading (40 min)</span>
        <span>Part IV Translation (30 min)</span>
      </div>

      <div class="cet-candidate-line">
        <span>学校：______________________</span>
        <span>姓名：__________________</span>
        <span>准考证号：____________________________</span>
      </div>
    </header>

    <!-- Continuous Parts -> Sections -> Question Groups -->
    <section
      v-for="(part, pIdx) in cetParts"
      :id="`cet-part-${part.key}`"
      :key="`${part.key}-${pIdx}`"
      :data-cet-part-key="part.key"
      class="cet-part"
      :class="{ 'is-not-first-part': pIdx > 0 }"
    >
      <!-- Official 3-Column CET Part Heading (no heavy borders) -->
      <div class="cet-part-header">
        <span class="cet-part-roman">{{ part.roman }}</span>
        <span class="cet-part-name">{{ part.englishTitle }}</span>
        <span class="cet-part-time">({{ part.suggestedMinutes }} minutes)</span>
      </div>

      <div
        v-if="part.key === 'listening' && getPartAudioItem(part)"
        class="cet-part-listening-bar no-print"
      >
        <div class="cet-part-listening-info">
          <el-icon color="var(--el-color-primary)"><Headset /></el-icon>
          <span>完整听力音频</span>
        </div>
        <el-button
          type="primary"
          size="small"
          :icon="VideoPlay"
          @click="emit('play-full-audio', getPartAudioItem(part)!)"
        >
          完整播放
        </el-button>
      </div>

      <!-- Sections inside each Part -->
      <div
        v-for="(sec, sIdx) in part.sections"
        :id="`cet-sec-${sec.key}-${sIdx}`"
        :key="`${sec.key}-${sIdx}`"
        class="cet-section"
      >
        <div v-if="sec.sectionLabel" class="cet-section-title">
          {{ sec.sectionLabel }}
        </div>

        <!-- Deduplicated Section Directions (for Listening & Reading sections) -->
        <p
          v-if="sec.directions && part.key !== 'writing' && part.key !== 'translation'"
          class="cet-section-directions"
        >
          <strong class="cet-dir-prefix">Directions: </strong>
          <span>{{ sec.directions.replace(/^Directions:\s*/i, '') }}</span>
        </p>

        <!-- Each Question Group continuously rendered with scroll-spy anchor -->
        <div
          v-for="(item, gIdx) in sec.items"
          :id="`cet-group-${item.item_id}`"
          :key="item.item_id"
          :data-cet-group-id="item.item_id"
          class="cet-group-anchor"
        >
          <CetSubjectiveSection
            v-if="item.group_type === 'writing' || item.group_type === 'translation'"
            :item="item"
            :mode="resolveItemMode(item)"
            :session-id="sessionId"
            :answers="answers"
            :show-answers="showAnswers"
            :include-answer-lines="printOptions?.includeAnswerLines ?? true"
            :show-answers-in-print="effectiveShowAnswersInPrint"
            @answer="(qid, val) => emit('answer', qid, val)"
            @graded="(u) => emit('graded', u)"
            @attempt-answer="emit('attempt-answer')"
          />

          <CetListeningSection
            v-else-if="item.group_type === 'listening'"
            :item="item"
            :mode="resolveItemMode(item)"
            :answers="answers"
            :flagged-ids="flaggedIds"
            :strict-mock="strictMock"
            :show-stems="effectiveShowListeningStems"
            :show-answers="showAnswers"
            :show-answers-in-print="effectiveShowAnswersInPrint"
            :is-audio-active="activeAudioItemId === item.item_id"
            :active-audio-sec="activeAudioSec"
            :focused-question-id="focusedQuestionId"
            @answer="(qid, val) => emit('answer', qid, val)"
            @toggle-flag="(qid) => emit('toggle-flag', qid)"
            @toggle-bookmark="(q) => emit('toggle-bookmark', q)"
            @toggle-wrong-book="(q) => emit('toggle-wrong-book', q)"
            @attempt-answer="emit('attempt-answer')"
            @play-audio="(p) => emit('play-audio', p)"
            @focus-question="(qid) => emit('focus-question', qid)"
          />

          <CetBankedClozeSection
            v-else-if="item.group_type === 'banked_cloze'"
            :item="item"
            :mode="resolveItemMode(item)"
            :answers="answers"
            :show-answers="showAnswers"
            :show-answers-in-print="effectiveShowAnswersInPrint"
            :focused-question-id="focusedQuestionId"
            :auto-next="autoNext"
            :is-active-group="currentActiveGroupId === item.item_id"
            @answer="(qid, val) => emit('answer', qid, val)"
            @attempt-answer="emit('attempt-answer')"
            @focus-question="(qid) => emit('focus-question', qid)"
          />

          <CetLongReadingSection
            v-else-if="item.group_type === 'long_reading'"
            :item="item"
            :mode="resolveItemMode(item)"
            :answers="answers"
            :show-answers="showAnswers"
            :show-answers-in-print="effectiveShowAnswersInPrint"
            :focused-question-id="focusedQuestionId"
            :auto-next="autoNext"
            :is-active-group="currentActiveGroupId === item.item_id"
            @answer="(qid, val) => emit('answer', qid, val)"
            @toggle-bookmark="(q) => emit('toggle-bookmark', q)"
            @toggle-wrong-book="(q) => emit('toggle-wrong-book', q)"
            @attempt-answer="emit('attempt-answer')"
            @focus-question="(qid) => emit('focus-question', qid)"
          />

          <CetCarefulReadingSection
            v-else
            :item="item"
            :passage-index="gIdx"
            :mode="resolveItemMode(item)"
            :answers="answers"
            :flagged-ids="flaggedIds"
            :show-answers="showAnswers"
            :show-answers-in-print="effectiveShowAnswersInPrint"
            :focused-question-id="focusedQuestionId"
            @answer="(qid, val) => emit('answer', qid, val)"
            @toggle-flag="(qid) => emit('toggle-flag', qid)"
            @toggle-bookmark="(q) => emit('toggle-bookmark', q)"
            @toggle-wrong-book="(q) => emit('toggle-wrong-book', q)"
            @attempt-answer="emit('attempt-answer')"
            @focus-question="(qid) => emit('focus-question', qid)"
          />

          <!-- Per-Group Instant Submit Bar in Free Practice -->
          <div
            v-if="mode === 'practice' && allowGroupSubmit"
            class="cet-group-submit-bar no-print"
          >
            <el-tag v-if="item.status === 'completed'" type="success" effect="light" size="small">
              本题组已实时判分
            </el-tag>
            <el-button
              v-else
              type="primary"
              plain
              size="small"
              :loading="submittingItemId === item.item_id"
              @click="emit('submit-group', item.item_id)"
            >
              提交本题组并实时判分
            </el-button>
          </div>
        </div>
      </div>
    </section>

    <footer class="cet-paper-footer">
      — End of Examination Paper · YAET CET Platform —
    </footer>

    <CetInkOverlay v-if="inkKey" :ink-key="inkKey" />
  </article>
</template>

<style scoped>
.cet-paper-sheet {
  position: relative;
  isolation: isolate;
  background-color: var(--cet-paper-bg);
  color: var(--cet-paper-ink);
  max-width: 820px;
  width: 100%;
  margin: 0 auto;
  padding: 40px 52px 56px;
  border: 1px solid var(--cet-paper-border);
  box-shadow: 0 2px 16px rgba(0, 0, 0, 0.08);
  border-radius: 4px;
}

.cet-paper-sheet.is-zoomed {
  width: 820px;
  max-width: none;
}

.cet-masthead {
  margin-bottom: 26px;
}

.cet-masthead-top {
  display: flex;
  justify-content: space-between;
  align-items: center;
  font-family: 'SimSun', 'Songti SC', Georgia, serif;
  font-size: 12.5px;
  color: var(--cet-paper-muted);
  letter-spacing: 0.5px;
  margin-bottom: 12px;
}

.cet-main-title {
  font-family: 'SimSun', 'Songti SC', 'Noto Serif SC', Georgia, serif;
  font-size: 24px;
  font-weight: 700;
  text-align: center;
  color: var(--cet-paper-ink);
  margin: 0 0 6px;
  letter-spacing: 1px;
}

.cet-english-subtitle {
  font-family: 'Times New Roman', Georgia, serif;
  font-size: 16px;
  font-weight: 700;
  letter-spacing: 2px;
  text-align: center;
  color: var(--cet-paper-ink);
}

.cet-band-subtitle {
  font-family: 'Times New Roman', Georgia, serif;
  font-size: 14px;
  font-style: italic;
  text-align: center;
  color: var(--cet-paper-ink-soft);
  margin-top: 2px;
}

.cet-double-rule {
  margin: 14px 0 10px;
  border-top: 2.5px solid var(--cet-paper-rule);
  border-bottom: 1px solid var(--cet-paper-rule);
  height: 3px;
}

.cet-exam-meta-bar {
  display: flex;
  flex-wrap: wrap;
  justify-content: center;
  gap: 8px 18px;
  font-family: 'Times New Roman', Georgia, serif;
  font-size: 12.5px;
  color: var(--cet-paper-muted);
  padding-bottom: 10px;
  border-bottom: 1px solid var(--cet-paper-divider);
}

.cet-candidate-line {
  display: flex;
  flex-wrap: wrap;
  justify-content: space-between;
  gap: 8px 16px;
  margin-top: 12px;
  font-family: 'SimSun', 'Songti SC', serif;
  font-size: 13px;
  color: var(--cet-paper-muted);
}

.cet-part {
  margin-top: 28px;
  scroll-margin-top: 78px;
}

.cet-part-header {
  display: grid;
  grid-template-columns: 1fr auto 1fr;
  align-items: baseline;
  gap: 12px;
  font-family: 'Times New Roman', Georgia, serif;
  font-size: 18px;
  font-weight: 700;
  color: var(--cet-paper-ink);
  padding: 4px 0 8px;
  margin-bottom: 10px;
  break-after: avoid;
}

.cet-part-roman {
  text-align: left;
}

.cet-part-name {
  text-align: center;
}

.cet-part-time {
  text-align: right;
  font-weight: 700;
  font-size: 15px;
}

.cet-part-listening-bar {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 12px;
  padding: 6px 12px;
  margin: 4px 0 12px;
  border-radius: 6px;
  background-color: var(--el-fill-color-lighter);
  border: 1px solid var(--el-border-color-lighter);
}

.cet-part-listening-info {
  display: flex;
  align-items: center;
  gap: 6px;
  font-size: 13px;
  font-weight: 600;
  color: var(--el-text-color-primary);
}

.cet-section {
  margin-bottom: 20px;
}

.cet-section-title {
  font-family: 'Times New Roman', Georgia, serif;
  font-size: 16px;
  font-weight: 700;
  color: var(--cet-paper-ink);
  margin: 16px 0 6px;
  break-after: avoid;
}

.cet-section-directions {
  font-family: 'Times New Roman', Georgia, serif;
  font-size: 15px;
  line-height: 1.7;
  color: var(--cet-paper-ink-soft);
  text-align: justify;
  margin: 0 0 12px;
  break-inside: avoid;
}

.cet-dir-prefix {
  font-weight: 700;
  font-style: normal;
}

.cet-section-directions > span {
  font-style: italic;
}

.cet-group-anchor {
  scroll-margin-top: 106px;
}

.cet-group-submit-bar {
  display: flex;
  justify-content: flex-end;
  margin: 8px 0 18px;
  padding-top: 8px;
  border-top: 1px dashed var(--el-border-color-lighter);
}

.cet-paper-footer {
  margin-top: 36px;
  padding-top: 14px;
  border-top: 1px solid var(--cet-paper-divider);
  text-align: center;
  font-family: 'Times New Roman', Georgia, serif;
  font-style: italic;
  font-size: 12.5px;
  color: var(--cet-paper-muted);
}

@media (max-width: 768px) {
  .cet-paper-sheet {
    padding: 24px 18px 36px;
  }
}

@media print {
  .cet-paper-sheet {
    zoom: 1 !important;
    max-width: none !important;
    width: 100% !important;
    margin: 0 !important;
    padding: 0 !important;
    border: none !important;
    box-shadow: none !important;
    border-radius: 0 !important;
    background: #ffffff !important;
  }

  .cet-section-directions {
    background: transparent !important;
    border-left-color: #222 !important;
    padding: 4px 10px !important;
  }

  .cet-page-break-parts .cet-part.is-not-first-part {
    break-before: page;
    page-break-before: always;
  }
}
</style>
