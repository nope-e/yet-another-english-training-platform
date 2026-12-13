<script setup lang="ts">
import { computed, nextTick, onMounted, ref } from 'vue'
import { useRoute, useRouter } from 'vue-router'
import { ElMessage } from 'element-plus'
import { ArrowLeft, Menu, Printer } from '@element-plus/icons-vue'
import { reviewApi, sessionsApi } from '@/api'
import {
  GROUP_TYPE_LABELS,
  PRACTICE_MODE_LABELS,
  type PracticeQuestion,
  type PracticeSessionItem,
  type SessionDetail,
} from '@/types'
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
import { usePaperZoomStore } from '@/stores/paperZoom'

const route = useRoute()
const router = useRouter()
const paperZoom = usePaperZoomStore()
const sessionId = computed(() => Number(route.params.sessionId))

const loading = ref(false)
const session = ref<SessionDetail | null>(null)
const activeGroupId = ref<number | null>(null)
const mobileNavVisible = ref(false)
const pdfDialogVisible = ref(false)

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
  includeAnswerLines: false,
  includeListeningStems: true,
  pageBreakByPart: false,
  includeAnswersInReport: true,
})

const paperTitle = computed(
  () => session.value?.paper_title || `练习报告 #${sessionId.value}`,
)

const activeItem = computed(
  () => session.value?.items.find((i) => i.item_id === activeGroupId.value) ?? null,
)

const activeAudioItemId = computed(() => {
  if (!audioItem.value) return null
  if (audioMode.value === 'section') return audioItem.value.item_id
  const matched = session.value?.items.find(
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

const answersMap = computed(() => {
  const m: Record<number, string> = {}
  if (!session.value) return m
  for (const item of session.value.items) {
    for (const q of item.questions) {
      if (q.user_answer != null) m[q.id] = q.user_answer
    }
  }
  return m
})

const accuracy = computed(() => {
  if (!session.value || session.value.total_questions <= 0) return 0
  return Math.round((session.value.correct_count / session.value.total_questions) * 1000) / 10
})

async function fetchReport() {
  loading.value = true
  try {
    const data = await sessionsApi.detail(sessionId.value)
    session.value = data
    activeGroupId.value = data.items[0]?.item_id ?? null
    audioMode.value = 'full'
    audioItem.value = data.items.find((i) => i.group_type === 'listening' && i.audio_url) ?? null
  } finally {
    loading.value = false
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
  session.value = updated
}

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

async function handleExportPdf() {
  pdfDialogVisible.value = false
  await nextTick()
  setTimeout(() => {
    triggerVectorPdfExport(`${paperTitle.value}_成绩与解析报告`)
  }, 180)
}

onMounted(fetchReport)
</script>

<template>
  <div class="cet-workspace-shell" v-loading="loading">
    <!-- Sleek 48px Top Sticky Report Header -->
    <header class="cet-sticky-header no-print">
      <div class="header-left">
        <el-button text size="small" :icon="ArrowLeft" @click="router.push('/dashboard')">
          返回看板
        </el-button>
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
          <template v-if="session">
            <el-tag size="small" :type="session.exam_type === 'cet4' ? 'primary' : 'warning'">
              {{ session.exam_type.toUpperCase() }} · {{ PRACTICE_MODE_LABELS[session.mode] }}
            </el-tag>
            <el-tag size="small" type="success" effect="light">
              710 估分：{{ session.scaled_score ?? '--' }} 分
            </el-tag>
          </template>
        </div>
      </div>

      <CetInkToolbar v-if="session" />

      <el-space :size="8" wrap>
        <CetPaperZoomControl />
        <ThemeToggleButton />
        <el-button plain size="small" :icon="Printer" :disabled="!session" @click="pdfDialogVisible = true">
          导出 PDF
        </el-button>
        <el-button plain size="small" @click="router.push('/review')">查看错题本</el-button>
        <el-button type="primary" size="small" @click="router.push('/papers')">再练一套</el-button>
      </el-space>
    </header>

    <CetContextSubBar
      v-if="session"
      :active-item="activeItem"
      @jump-question="jumpToQuestion"
      @jump-element="scrollToElement"
      @play-listening="handlePlayListeningGroup"
    />

    <div
      v-if="session"
      class="cet-workspace-body"
      :style="{ paddingRight: paperZoom.workspaceRightPadding }"
    >
      <aside class="cet-nav-column no-print">
        <CetPaperNavigator
          :items="session.items"
          :exam-type="session.exam_type"
          mode="review"
          :active-group-id="activeGroupId"
          :answers="answersMap"
          @jump-group="jumpToGroup"
          @jump-question="jumpToQuestion"
          @jump-part="jumpToPart"
        />
      </aside>

      <main class="cet-sheet-column">
        <el-card shadow="never" class="report-summary-card no-print">
          <template #header>
            <div class="summary-header">
              <el-text tag="b" size="large">成绩与 710 分制估分总览</el-text>
              <el-text size="small" type="info">
                交卷时间：{{ session.submitted_at ? new Date(session.submitted_at).toLocaleString() : '-' }}
              </el-text>
            </div>
          </template>

          <el-row :gutter="16">
            <el-col :xs="12" :sm="6">
              <el-statistic title="710 分制估分" :value="session.scaled_score ?? 0" :precision="1" suffix="/ 710" />
            </el-col>
            <el-col :xs="12" :sm="6">
              <el-statistic title="客观题正确率" :value="accuracy" :precision="1" suffix="%" />
            </el-col>
            <el-col :xs="12" :sm="6">
              <el-statistic
                title="客观题折算分"
                :value="session.objective_score ?? 0"
                :precision="1"
                :suffix="`/ ${session.section_scores?.objective_max ?? 497}`"
              />
            </el-col>
            <el-col :xs="12" :sm="6">
              <el-statistic
                title="本次用时"
                :value="Math.max(1, Math.round(session.elapsed_sec / 60))"
                suffix="分钟"
              />
            </el-col>
          </el-row>

          <el-divider v-if="session.section_scores?.sections?.length" style="margin: 16px 0" />

          <el-row v-if="session.section_scores?.sections?.length" :gutter="10">
            <el-col
              v-for="sec in session.section_scores.sections"
              :key="sec.group_type"
              :xs="12"
              :sm="8"
              :md="4"
            >
              <el-card shadow="never" body-style="padding: 10px 12px" class="sec-mini-card">
                <el-text size="small" type="info">{{ GROUP_TYPE_LABELS[sec.group_type] }}</el-text>
                <div class="sec-mini-score">
                  {{ sec.earned_score }} <span class="sec-mini-max">/ {{ sec.max_score }}</span>
                </div>
                <el-progress
                  :percentage="Math.min(100, Math.round(sec.accuracy))"
                  :stroke-width="5"
                  :show-text="false"
                  :status="sec.accuracy >= 70 ? 'success' : sec.accuracy >= 50 ? '' : 'exception'"
                />
              </el-card>
            </el-col>
          </el-row>
        </el-card>

        <CetPaperSheet
          :title="paperTitle"
          :exam-type="session.exam_type"
          :time-limit-sec="session.time_limit_sec"
          :items="session.items"
          mode="review"
          :session-id="session.id"
          :answers="answersMap"
          :show-listening-stems="true"
          :print-options="printOptions"
          :active-audio-item-id="activeAudioItemId"
          :active-audio-sec="audioSec"
          :ink-key="`session:${session.id}`"
          @toggle-bookmark="toggleBookmark"
          @toggle-wrong-book="toggleWrongBook"
          @graded="handleGraded"
          @active-group-change="(id) => (activeGroupId = id)"
          @play-audio="handlePlayAudio"
          @play-full-audio="handlePlayFullAudio"
          @listening-visible-change="(v) => (listeningVisible = v)"
        />
      </main>
    </div>

    <CetFloatingAudioBar
      :item="audioItem"
      :mode="audioMode"
      :visible="listeningVisible"
      :request-play="playRequest"
      @timeupdate="(p) => (audioSec = p.sec)"
      @return-full="handleReturnFullAudio"
    />

    <el-drawer
      v-if="session"
      v-model="mobileNavVisible"
      title="快速找题组 / 答题卡"
      direction="ltr"
      size="320px"
      class="no-print"
    >
      <CetPaperNavigator
        :items="session.items"
        :exam-type="session.exam_type"
        mode="review"
        :active-group-id="activeGroupId"
        :answers="answersMap"
        @jump-group="jumpToGroup"
        @jump-question="jumpToQuestion"
        @jump-part="jumpToPart"
      />
    </el-drawer>

    <PdfExportDialog
      v-if="session"
      v-model:visible="pdfDialogVisible"
      v-model:options="printOptions"
      :paper-title="`${paperTitle}_成绩与解析报告`"
      :is-report="true"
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

.report-summary-card {
  max-width: 820px;
  margin: 0 auto 18px;
}

.summary-header {
  display: flex;
  align-items: center;
  justify-content: space-between;
}

.sec-mini-card {
  background-color: var(--el-fill-color-lighter);
  margin-bottom: 8px;
}

.sec-mini-score {
  font-size: 16px;
  font-weight: 700;
  color: var(--el-text-color-primary);
  margin: 4px 0 6px;
}

.sec-mini-max {
  font-size: 11px;
  font-weight: 400;
  color: var(--el-text-color-secondary);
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
