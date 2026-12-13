<script setup lang="ts">
import { computed, nextTick, onBeforeUnmount, onMounted, ref, watch } from 'vue'
import { useRoute, useRouter } from 'vue-router'
import { ElMessage, ElMessageBox } from 'element-plus'
import { ArrowLeft, Check, Menu, Printer, Timer } from '@element-plus/icons-vue'
import { reviewApi } from '@/api'
import { usePracticeStore } from '@/stores/practice'
import { usePaperZoomStore } from '@/stores/paperZoom'
import { PRACTICE_MODE_LABELS, type PracticeQuestion, type PracticeSessionItem, type SessionDetail } from '@/types'
import {
  buildCetHierarchy,
  getPartKeyForGroup,
  triggerVectorPdfExport,
  type CetPartKey,
  type CetPrintOptions,
} from '@/utils/cetPaper'
import CetPaperSheet from '@/components/cet/CetPaperSheet.vue'
import CetPaperNavigator from '@/components/cet/CetPaperNavigator.vue'
import CetContextSubBar from '@/components/cet/CetContextSubBar.vue'
import CetFloatingAudioBar from '@/components/cet/CetFloatingAudioBar.vue'
import PdfExportDialog from '@/components/cet/PdfExportDialog.vue'
import CetPaperZoomControl from '@/components/cet/CetPaperZoomControl.vue'
import CetInkToolbar from '@/components/cet/CetInkToolbar.vue'
import ThemeToggleButton from '@/components/common/ThemeToggleButton.vue'

const route = useRoute()
const router = useRouter()
const store = usePracticeStore()
const paperZoom = usePaperZoomStore()

const submitting = ref(false)
const activeGroupId = ref<number | null>(null)
const focusedQuestionId = ref<number | null>(null)
const AUTO_NEXT_STORAGE_KEY = 'cet_practice_auto_next'
const autoNext = ref<boolean>(localStorage.getItem(AUTO_NEXT_STORAGE_KEY) !== 'false')
const mobileNavVisible = ref(false)
const pdfDialogVisible = ref(false)
let clockInterval: ReturnType<typeof setInterval> | null = null

watch(autoNext, (val) => {
  localStorage.setItem(AUTO_NEXT_STORAGE_KEY, String(val))
})

const audioItem = ref<PracticeSessionItem | null>(null)
const audioMode = ref<'full' | 'section'>('full')
const listeningVisible = ref(false)
const audioSec = ref(0)
const playRequest = ref<{
  itemId: number
  start: number
  end?: number | null
  mode?: 'full' | 'section'
  nonce: number
} | null>(null)

const printOptions = ref<CetPrintOptions>({
  includeAnswerLines: true,
  includeListeningStems: false,
  pageBreakByPart: false,
  includeAnswersInReport: false,
  includePracticeProgress: true,
})

const sessionId = computed(() => Number(route.params.sessionId))

const paperTitle = computed(
  () => store.session?.paper_title || `分题专项练习 #${sessionId.value}`,
)

const activeItem = computed(
  () => store.session?.items.find((i) => i.item_id === activeGroupId.value) ?? null,
)

interface AnswerableQuestionEntry {
  question: PracticeQuestion
  item: PracticeSessionItem
  displayNo: number
  validLabels: Map<string, string>
}

const answerableQuestions = computed<AnswerableQuestionEntry[]>(() => {
  const s = store.session
  if (!s) return []
  const parts = buildCetHierarchy(s.items, s.exam_type)
  const list: AnswerableQuestionEntry[] = []

  for (const part of parts) {
    for (const sec of part.sections) {
      for (const item of sec.items) {
        if (item.status === 'completed') continue
        if (item.group_type === 'writing' || item.group_type === 'translation') continue

        for (const q of item.questions) {
          const validLabels = new Map<string, string>()
          if (item.group_type === 'banked_cloze') {
            const wb: { label: string }[] = item.content?.word_bank || []
            for (const w of wb) {
              if (w.label) validLabels.set(w.label.toUpperCase(), w.label)
            }
          } else if (item.group_type === 'long_reading') {
            const paras: { label: string }[] = item.content?.paragraphs || []
            for (const p of paras) {
              if (p.label) validLabels.set(p.label.toUpperCase(), p.label)
            }
          } else {
            for (const opt of q.options || []) {
              if (opt.label) validLabels.set(opt.label.toUpperCase(), opt.label)
            }
          }

          list.push({
            question: q,
            item,
            displayNo: q.display_no ?? q.order_in_group,
            validLabels,
          })
        }
      }
    }
  }
  return list
})

const focusedEntry = computed<AnswerableQuestionEntry | null>(() => {
  if (focusedQuestionId.value == null) return null
  return answerableQuestions.value.find((e) => e.question.id === focusedQuestionId.value) ?? null
})

const focusedQuestionNo = computed<number | null>(() => focusedEntry.value?.displayNo ?? null)

watch(
  answerableQuestions,
  (list) => {
    if (list.length === 0) {
      focusedQuestionId.value = null
      return
    }
    if (focusedQuestionId.value == null || !list.some((e) => e.question.id === focusedQuestionId.value)) {
      focusedQuestionId.value = list[0]!.question.id
    }
  },
  { immediate: true },
)

function ensureQuestionVisible(questionId: number, forceCenter = false) {
  const el = document.getElementById(`cet-q-${questionId}`)
  if (!el) return
  if (forceCenter) {
    el.scrollIntoView({ behavior: 'smooth', block: 'center' })
    return
  }
  const rect = el.getBoundingClientRect()
  if (rect.top < 110 || rect.bottom > window.innerHeight - 90) {
    el.scrollIntoView({ behavior: 'smooth', block: 'center' })
  }
}

function setFocusedQuestion(questionId: number) {
  const entry = answerableQuestions.value.find((e) => e.question.id === questionId)
  if (entry) {
    focusedQuestionId.value = entry.question.id
    activeGroupId.value = entry.item.item_id
  }
}

function moveFocusBy(delta: number) {
  const list = answerableQuestions.value
  if (list.length === 0) return
  const curIdx = list.findIndex((e) => e.question.id === focusedQuestionId.value)
  let nextIdx: number
  if (curIdx < 0) {
    nextIdx = delta >= 0 ? 0 : list.length - 1
  } else {
    nextIdx = Math.max(0, Math.min(list.length - 1, curIdx + delta))
  }
  const next = list[nextIdx]!
  focusedQuestionId.value = next.question.id
  activeGroupId.value = next.item.item_id
  ensureQuestionVisible(next.question.id)
}

function jumpToFocusedQuestion() {
  if (focusedQuestionId.value != null) {
    ensureQuestionVisible(focusedQuestionId.value, true)
  }
}

function isEditableElement(target: EventTarget | null): boolean {
  const el = target as HTMLElement | null
  if (!el) return false
  if (el.isContentEditable) return true
  const tag = el.tagName
  if (tag === 'INPUT' || tag === 'TEXTAREA' || tag === 'SELECT') return true
  return Boolean(el.closest('input, textarea, select, [contenteditable="true"]'))
}

function hasBlockingModal(): boolean {
  if (pdfDialogVisible.value || mobileNavVisible.value) return true
  return Boolean(document.querySelector('.el-overlay.is-message-box'))
}

function handleKeyboardAnswering(e: KeyboardEvent) {
  if (e.isComposing || e.ctrlKey || e.metaKey || e.altKey) return
  if (!store.session || store.session.status !== 'in_progress') return
  if (answerableQuestions.value.length === 0) return
  if (hasBlockingModal() || isEditableElement(e.target)) return

  if (e.key === 'ArrowDown' || e.key === 'ArrowRight') {
    e.preventDefault()
    moveFocusBy(1)
    return
  }

  if (e.key === 'ArrowUp' || e.key === 'ArrowLeft') {
    e.preventDefault()
    moveFocusBy(-1)
    return
  }

  if (e.key === 'Tab') {
    e.preventDefault()
    moveFocusBy(e.shiftKey ? -1 : 1)
    return
  }

  if (e.key === 'Backspace' || e.key === 'Delete') {
    if (focusedEntry.value) {
      e.preventDefault()
      store.setAnswer(focusedEntry.value.question.id, '')
    }
    return
  }

  if (e.key === 'Escape') {
    if (focusedEntry.value && store.answers[focusedEntry.value.question.id]) {
      e.preventDefault()
      e.stopPropagation()
      store.setAnswer(focusedEntry.value.question.id, '')
    }
    return
  }

  if (/^[a-zA-Z]$/.test(e.key)) {
    const entry = focusedEntry.value ?? answerableQuestions.value[0]
    if (!entry) return
    const canonical = entry.validLabels.get(e.key.toUpperCase())
    if (!canonical) return

    e.preventDefault()
    focusedQuestionId.value = entry.question.id
    activeGroupId.value = entry.item.item_id
    store.setAnswer(entry.question.id, canonical)

    if (autoNext.value) {
      moveFocusBy(1)
    } else {
      ensureQuestionVisible(entry.question.id)
    }
  }
}

const activeAudioItemId = computed(() => {
  if (!audioItem.value) return null
  if (audioMode.value === 'section') return audioItem.value.item_id
  const matched = store.session?.items.find(
    (i) =>
      i.group_type === 'listening' &&
      i.audio_url === audioItem.value?.audio_url &&
      i.audio_start_sec != null &&
      i.audio_end_sec != null &&
      audioSec.value >= i.audio_start_sec &&
      audioSec.value <= i.audio_end_sec,
  )
  return matched?.item_id ?? audioItem.value.item_id
})

const timerText = computed(() => {
  const s = store.session
  if (!s) return '00:00'
  if (s.is_timed && s.time_limit_sec) {
    const rem = Math.max(0, s.time_limit_sec - store.elapsedSec)
    const h = Math.floor(rem / 3600)
    const m = Math.floor((rem % 3600) / 60)
    const sec = rem % 60
    return h > 0
      ? `${String(h).padStart(2, '0')}:${String(m).padStart(2, '0')}:${String(sec).padStart(2, '0')}`
      : `${String(m).padStart(2, '0')}:${String(sec).padStart(2, '0')}`
  }
  const m = Math.floor(store.elapsedSec / 60)
  const sec = store.elapsedSec % 60
  return `${String(m).padStart(2, '0')}:${String(sec).padStart(2, '0')}`
})

const isLowTime = computed(() => {
  const s = store.session
  if (!s?.is_timed || !s.time_limit_sec) return false
  return s.time_limit_sec - store.elapsedSec <= 300
})

function scrollToElement(id: string) {
  const el = document.getElementById(id)
  el?.scrollIntoView({ behavior: 'smooth', block: 'start' })
  mobileNavVisible.value = false
}

function jumpToGroup(itemId: number) {
  activeGroupId.value = itemId
  const firstInGroup = answerableQuestions.value.find((e) => e.item.item_id === itemId)
  if (firstInGroup) {
    focusedQuestionId.value = firstInGroup.question.id
  }
  scrollToElement(`cet-group-${itemId}`)
}

function jumpToQuestion(questionId: number, itemId: number) {
  activeGroupId.value = itemId
  setFocusedQuestion(questionId)
  const qEl = document.getElementById(`cet-q-${questionId}`)
  if (qEl) {
    qEl.scrollIntoView({ behavior: 'smooth', block: 'center' })
  } else {
    scrollToElement(`cet-group-${itemId}`)
  }
  mobileNavVisible.value = false
}

function jumpToPart(partKey: CetPartKey) {
  const firstInPart = answerableQuestions.value.find(
    (e) => getPartKeyForGroup(e.item.group_type) === partKey,
  )
  if (firstInPart) {
    focusedQuestionId.value = firstInPart.question.id
  }
  scrollToElement(`cet-part-${partKey}`)
}

function handlePlayAudio(payload: {
  item: PracticeSessionItem
  start: number
  end?: number | null
}) {
  audioMode.value = 'section'
  audioItem.value = payload.item
  playRequest.value = {
    itemId: payload.item.item_id,
    start: payload.start,
    end: payload.end ?? null,
    mode: 'section',
    nonce: Date.now(),
  }
}

function handlePlayFullAudio(item: PracticeSessionItem) {
  audioMode.value = 'full'
  audioItem.value = item
  playRequest.value = {
    itemId: item.item_id,
    start: 0,
    end: null,
    mode: 'full',
    nonce: Date.now(),
  }
}

function handleReturnFullAudio() {
  audioMode.value = 'full'
}

function handlePlayListeningGroup(item: PracticeSessionItem) {
  handlePlayAudio({
    item,
    start: item.audio_start_sec ?? 0,
    end: item.audio_end_sec ?? null,
  })
}

async function handleSubmitGroup(itemId: number) {
  const updated = await store.submitItem(itemId)
  if (updated) {
    ElMessage.success('本题组已实时判分，可对照解析或继续作答下一题组')
  }
}

async function toggleBookmark(q: PracticeQuestion) {
  const next = !q.is_bookmarked
  await reviewApi.update(q.id, { is_bookmarked: next })
  q.is_bookmarked = next
  ElMessage.success(next ? '已收藏' : '已取消收藏')
}

async function toggleWrongBook(q: PracticeQuestion) {
  const next = !q.is_in_wrong_book
  await reviewApi.update(q.id, { is_in_wrong_book: next })
  q.is_in_wrong_book = next
  ElMessage.success(next ? '已加入错题本' : '已移出错题本')
}

function handleGraded(updated: SessionDetail) {
  store.hydrate(updated)
}

async function handleSubmit() {
  const unanswered = store.totalQuestionSlots - store.answeredCount
  const msg =
    unanswered > 0
      ? `还有 ${unanswered} 道题未填写答案，确定现在交卷并立即判分吗？`
      : '全部题目已作答完毕，确定交卷并查看 710 分制估分报告吗？'

  await ElMessageBox.confirm(msg, '交卷确认', {
    confirmButtonText: '确认交卷',
    cancelButtonText: '继续检查',
    type: 'info',
  })

  submitting.value = true
  try {
    const submitted = await store.submitCurrentSession()
    if (submitted) {
      ElMessage.success('交卷成功！正在前往成绩与精析报告')
      router.replace(`/practice/${submitted.id}/report`)
    }
  } finally {
    submitting.value = false
  }
}

async function handleBack() {
  await store.flushSave()
  router.push('/papers')
}

async function handleExportPdf() {
  pdfDialogVisible.value = false
  await nextTick()
  setTimeout(() => {
    triggerVectorPdfExport(paperTitle.value)
  }, 180)
}

onMounted(async () => {
  window.addEventListener('keydown', handleKeyboardAnswering, true)
  const detail = await store.loadSession(sessionId.value)
  if (detail.status === 'submitted') {
    router.replace(`/practice/${detail.id}/report`)
    return
  }
  activeGroupId.value = detail.items[0]?.item_id ?? null
  audioMode.value = 'full'
  audioItem.value = detail.items.find((i) => i.group_type === 'listening' && i.audio_url) ?? null

  clockInterval = setInterval(() => {
    if (store.session?.status === 'in_progress') {
      store.elapsedSec += 1
    }
  }, 1000)
})

onBeforeUnmount(() => {
  window.removeEventListener('keydown', handleKeyboardAnswering, true)
  if (clockInterval) clearInterval(clockInterval)
  void store.flushSave()
})
</script>

<template>
  <div class="cet-workspace-shell" v-loading="store.loading">
    <!-- Sleek 48px Top Sticky Practice Toolbar -->
    <header class="cet-sticky-header no-print">
      <div class="header-left">
        <el-button text size="small" :icon="ArrowLeft" @click="handleBack">暂存退出</el-button>
        <el-divider direction="vertical" />
        <el-button
          class="mobile-nav-btn"
          size="small"
          plain
          :icon="Menu"
          @click="mobileNavVisible = true"
        >
          题组 / 答题卡
        </el-button>
        <div class="header-title-wrap">
          <span class="header-title">{{ paperTitle }}</span>
          <el-tag
            v-if="store.session"
            size="small"
            :type="store.session.exam_type === 'cet4' ? 'primary' : 'warning'"
          >
            {{ store.session.exam_type.toUpperCase() }} · {{ PRACTICE_MODE_LABELS[store.session.mode] }}
          </el-tag>
          <el-text size="small" type="info">
            {{ store.answeredCount }}/{{ store.totalQuestionSlots }}
          </el-text>
          <el-tag v-if="store.saving" size="small" type="primary" effect="plain">保存中</el-tag>
          <el-tag v-else-if="store.lastSavedAt" size="small" type="success" effect="plain">
            已保存 {{ store.lastSavedAt }}
          </el-tag>
        </div>
      </div>

      <CetInkToolbar v-if="store.session" />

      <el-space :size="8" wrap>
        <CetPaperZoomControl />
        <ThemeToggleButton />
        <el-tag
          size="default"
          :type="isLowTime ? 'danger' : 'info'"
          effect="light"
          class="timer-tag"
        >
          <el-space :size="4">
            <el-icon><Timer /></el-icon>
            <span>{{ timerText }}</span>
          </el-space>
        </el-tag>

        <el-button size="small" plain :icon="Printer" :disabled="!store.session" @click="pdfDialogVisible = true">
          导出 PDF
        </el-button>

        <el-button
          type="primary"
          size="small"
          :icon="Check"
          :loading="submitting"
          :disabled="!store.session"
          @click="handleSubmit"
        >
          交卷判分
        </el-button>
      </el-space>
    </header>

    <CetContextSubBar
      v-if="store.session"
      :active-item="activeItem"
      :focused-question-id="focusedQuestionId"
      :focused-question-no="focusedQuestionNo"
      :auto-next="autoNext"
      :show-keyboard-controls="answerableQuestions.length > 0"
      @jump-question="jumpToQuestion"
      @jump-element="scrollToElement"
      @play-listening="handlePlayListeningGroup"
      @update:auto-next="(v) => (autoNext = v)"
      @focus-jump="jumpToFocusedQuestion"
    />

    <!-- Continuous Scrollable CET Paper + Sticky Quick Group Navigator -->
    <div
      v-if="store.session"
      class="cet-workspace-body"
      :style="{ paddingRight: paperZoom.workspaceRightPadding }"
    >
      <aside class="cet-nav-column no-print">
        <CetPaperNavigator
          :items="store.session.items"
          :exam-type="store.session.exam_type"
          mode="practice"
          :active-group-id="activeGroupId"
          :focused-question-id="focusedQuestionId"
          :answers="store.answers"
          :flagged-ids="store.flaggedIds"
          @jump-group="jumpToGroup"
          @jump-question="jumpToQuestion"
          @jump-part="jumpToPart"
        />
      </aside>

      <main class="cet-sheet-column">
        <CetPaperSheet
          :title="paperTitle"
          :exam-type="store.session.exam_type"
          :time-limit-sec="store.session.time_limit_sec"
          :items="store.session.items"
          mode="practice"
          :session-id="store.session.id"
          :answers="store.answers"
          :flagged-ids="store.flaggedIds"
          :strict-mock="store.session.is_timed && store.session.mode === 'full_paper'"
          :print-options="printOptions"
          :active-audio-item-id="activeAudioItemId"
          :active-audio-sec="audioSec"
          :allow-group-submit="!store.session.is_timed"
          :submitting-item-id="store.submittingItemId"
          :ink-key="`session:${store.session.id}`"
          :focused-question-id="focusedQuestionId"
          :auto-next="autoNext"
          @answer="(qid, val) => store.setAnswer(qid, val)"
          @toggle-flag="(qid) => store.toggleFlag(qid)"
          @toggle-bookmark="toggleBookmark"
          @toggle-wrong-book="toggleWrongBook"
          @graded="handleGraded"
          @submit-group="handleSubmitGroup"
          @active-group-change="(id) => (activeGroupId = id)"
          @play-audio="handlePlayAudio"
          @play-full-audio="handlePlayFullAudio"
          @listening-visible-change="(v) => (listeningVisible = v)"
          @focus-question="setFocusedQuestion"
        />

        <el-card shadow="never" class="bottom-submit-card no-print">
          <div class="bottom-submit-row">
            <el-space direction="vertical" :size="2" alignment="start">
              <el-text tag="b">已完成整卷浏览与作答？</el-text>
              <el-text size="small" type="info">
                当前已作答 {{ store.answeredCount }} / {{ store.totalQuestionSlots }} 题，交卷后立即生成 710 分制估分与解析报告
              </el-text>
            </el-space>
            <el-button type="primary" size="large" :icon="Check" :loading="submitting" @click="handleSubmit">
              确认交卷并评分
            </el-button>
          </div>
        </el-card>
      </main>
    </div>

    <CetFloatingAudioBar
      :item="audioItem"
      :mode="audioMode"
      :visible="listeningVisible"
      :strict-mock="Boolean(store.session?.is_timed && store.session?.mode === 'full_paper')"
      :request-play="playRequest"
      @timeupdate="(p) => (audioSec = p.sec)"
      @return-full="handleReturnFullAudio"
    />

    <el-drawer
      v-if="store.session"
      v-model="mobileNavVisible"
      title="快速找题组 / 答题卡"
      direction="ltr"
      size="320px"
      class="no-print"
    >
      <CetPaperNavigator
        :items="store.session.items"
        :exam-type="store.session.exam_type"
        mode="practice"
        :active-group-id="activeGroupId"
        :focused-question-id="focusedQuestionId"
        :answers="store.answers"
        :flagged-ids="store.flaggedIds"
        @jump-group="jumpToGroup"
        @jump-question="jumpToQuestion"
        @jump-part="jumpToPart"
      />
    </el-drawer>

    <PdfExportDialog
      v-if="store.session"
      v-model:visible="pdfDialogVisible"
      v-model:options="printOptions"
      :paper-title="paperTitle"
      :is-practice="true"
      @confirm="handleExportPdf"
    />

    <el-backtop :right="24" :bottom="80" class="no-print" />
  </div>
</template>

<style scoped>
.cet-workspace-shell {
  min-height: 100vh;
  background-color: var(--el-bg-color-page);
}

.cet-sticky-header {
  position: sticky;
  top: 0;
  z-index: 30;
  min-height: 48px;
  background-color: var(--el-bg-color);
  border-bottom: 1px solid var(--el-border-color-lighter);
  padding: 6px 20px;
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  justify-content: space-between;
  gap: 10px;
}

.header-left {
  display: flex;
  align-items: center;
  gap: 6px;
  min-width: 0;
}

.header-title-wrap {
  display: flex;
  align-items: center;
  gap: 8px;
  min-width: 0;
}

.header-title {
  font-size: 14px;
  font-weight: 700;
  color: var(--el-text-color-primary);
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
  max-width: 340px;
}

.timer-tag {
  font-family: ui-monospace, SFMono-Regular, Menlo, monospace;
  font-weight: 700;
}

.mobile-nav-btn {
  display: none;
}

.cet-workspace-body {
  width: 100%;
  box-sizing: border-box;
  padding: 18px 20px 88px;
  display: flex;
  align-items: flex-start;
  gap: 20px;
}

.cet-nav-column {
  width: 270px;
  flex-shrink: 0;
  position: sticky;
  top: 96px;
}

.cet-sheet-column {
  flex: 1;
  min-width: 0;
}

.bottom-submit-card {
  max-width: 820px;
  margin: 20px auto 0;
}

.bottom-submit-row {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  justify-content: space-between;
  gap: 12px;
}

@media (max-width: 1080px) {
  .cet-workspace-body {
    padding-right: 20px !important;
  }

  .cet-nav-column {
    display: none;
  }

  .mobile-nav-btn {
    display: inline-flex;
  }
}
</style>
