<script setup lang="ts">
import { computed, nextTick, onBeforeUnmount, onMounted, ref } from 'vue'
import { useRoute, useRouter } from 'vue-router'
import { ElMessage, ElMessageBox } from 'element-plus'
import { ArrowLeft, Check, Menu, Printer, Timer } from '@element-plus/icons-vue'
import { reviewApi } from '@/api'
import { usePracticeStore } from '@/stores/practice'
import { usePaperZoomStore } from '@/stores/paperZoom'
import { PRACTICE_MODE_LABELS, type PracticeQuestion, type PracticeSessionItem, type SessionDetail } from '@/types'
import {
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
const mobileNavVisible = ref(false)
const pdfDialogVisible = ref(false)
let clockInterval: ReturnType<typeof setInterval> | null = null

const audioItem = ref<PracticeSessionItem | null>(null)
const audioSec = ref(0)
const playRequest = ref<{
  itemId: number
  start: number
  end?: number | null
  nonce: number
} | null>(null)

const printOptions = ref<CetPrintOptions>({
  includeAnswerLines: true,
  includeListeningStems: false,
  pageBreakByPart: false,
  includeAnswersInReport: false,
})

const sessionId = computed(() => Number(route.params.sessionId))

const paperTitle = computed(
  () => store.session?.paper_title || `分题专项练习 #${sessionId.value}`,
)

const activeItem = computed(
  () => store.session?.items.find((i) => i.item_id === activeGroupId.value) ?? null,
)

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
  scrollToElement(`cet-group-${itemId}`)
}

function jumpToQuestion(questionId: number, itemId: number) {
  activeGroupId.value = itemId
  const qEl = document.getElementById(`cet-q-${questionId}`)
  if (qEl) {
    qEl.scrollIntoView({ behavior: 'smooth', block: 'center' })
  } else {
    scrollToElement(`cet-group-${itemId}`)
  }
  mobileNavVisible.value = false
}

function jumpToPart(partKey: CetPartKey) {
  scrollToElement(`cet-part-${partKey}`)
}

function handlePlayAudio(payload: {
  item: PracticeSessionItem
  start: number
  end?: number | null
}) {
  audioItem.value = payload.item
  playRequest.value = {
    itemId: payload.item.item_id,
    start: payload.start,
    end: payload.end ?? null,
    nonce: Date.now(),
  }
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
  const detail = await store.loadSession(sessionId.value)
  if (detail.status === 'submitted') {
    router.replace(`/practice/${detail.id}/report`)
    return
  }
  activeGroupId.value = detail.items[0]?.item_id ?? null
  audioItem.value = detail.items.find((i) => i.group_type === 'listening' && i.audio_url) ?? null

  clockInterval = setInterval(() => {
    if (store.session?.status === 'in_progress') {
      store.elapsedSec += 1
    }
  }, 1000)
})

onBeforeUnmount(() => {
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
      @jump-question="jumpToQuestion"
      @jump-element="scrollToElement"
      @play-listening="handlePlayListeningGroup"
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
          :active-audio-item-id="audioItem?.item_id ?? null"
          :active-audio-sec="audioSec"
          :allow-group-submit="!store.session.is_timed"
          :submitting-item-id="store.submittingItemId"
          :ink-key="`session:${store.session.id}`"
          @answer="(qid, val) => store.setAnswer(qid, val)"
          @toggle-flag="(qid) => store.toggleFlag(qid)"
          @toggle-bookmark="toggleBookmark"
          @toggle-wrong-book="toggleWrongBook"
          @graded="handleGraded"
          @submit-group="handleSubmitGroup"
          @active-group-change="(id) => (activeGroupId = id)"
          @play-audio="handlePlayAudio"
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
      :strict-mock="Boolean(store.session?.is_timed && store.session?.mode === 'full_paper')"
      :request-play="playRequest"
      @timeupdate="(p) => (audioSec = p.sec)"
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
