<script setup lang="ts">
import { computed, nextTick, onMounted, ref, watch } from 'vue'
import { useRoute, useRouter } from 'vue-router'
import { ElMessage } from 'element-plus'
import { ArrowLeft, Menu, Printer, Timer, VideoPlay } from '@element-plus/icons-vue'
import { papersApi, sessionsApi } from '@/api'
import { useAuthStore } from '@/stores/auth'
import { usePaperZoomStore } from '@/stores/paperZoom'
import type { PaperPreview, PracticeSessionItem } from '@/types'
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
const auth = useAuthStore()
const paperZoom = usePaperZoomStore()

const paperId = computed(() => Number(route.params.paperId))
const loading = ref(false)
const starting = ref(false)
const paper = ref<PaperPreview | null>(null)
const activeGroupId = ref<number | null>(null)
const mobileNavVisible = ref(false)
const showListeningStems = ref(false)
const showAnswers = ref(false)
const pdfDialogVisible = ref(false)

// Shared floating audio state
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
})

const activeItem = computed(
  () => paper.value?.items.find((i) => i.item_id === activeGroupId.value) ?? null,
)

const activeAudioItemId = computed(() => {
  if (!audioItem.value) return null
  if (audioMode.value === 'section') return audioItem.value.item_id
  const matched = paper.value?.items.find(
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

async function fetchPaper() {
  loading.value = true
  try {
    const data = await papersApi.preview(paperId.value)
    paper.value = data
    activeGroupId.value = data.items[0]?.item_id ?? null
    audioMode.value = 'full'
    audioItem.value = data.items.find((i) => i.group_type === 'listening' && i.audio_url) ?? null
  } finally {
    loading.value = false
  }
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

async function startPractice(isTimed: boolean) {
  if (!paper.value) return
  await auth.requireAuth(async () => {
    if (!paper.value) return
    starting.value = true
    try {
      const session = await sessionsApi.create({
        mode: paper.value.paper_type === 'custom' ? 'custom_paper' : 'full_paper',
        paper_id: paper.value.id,
        is_timed: isTimed,
      })
      router.push(`/practice/${session.id}`)
    } finally {
      starting.value = false
    }
  }, '请先登录账号，即可进入在线作答模式并享受交卷自动判分与 710 分制估分报告。')
}

function handleAttemptAnswer() {
  if (!auth.isAuthenticated) {
    auth.openAuthDialog(
      '当前为游客浏览模式，登录后即可点击作答、自动保存进度并获得 710 分制评分报告。',
      async () => {
        await startPractice(false)
      },
    )
  } else {
    ElMessage.info('当前为只读浏览模式，点击右上角「做题评分」或「限时模考」即可开始做题')
  }
}

async function handleExportPdf() {
  if (!paper.value) return
  pdfDialogVisible.value = false
  await nextTick()
  setTimeout(() => {
    triggerVectorPdfExport(paper.value!.title)
  }, 180)
}

watch(showAnswers, (val) => {
  printOptions.value.includeAnswersInReport = val
})
watch(paperId, fetchPaper)
onMounted(fetchPaper)
</script>

<template>
  <div class="cet-workspace-shell" v-loading="loading">
    <!-- Sleek 48px Top Sticky Header -->
    <header class="cet-sticky-header no-print">
      <div class="header-left">
        <el-button text size="small" :icon="ArrowLeft" @click="router.push('/papers')">
          真题库
        </el-button>
        <el-divider direction="vertical" />
        <el-button
          class="mobile-nav-btn"
          size="small"
          plain
          :icon="Menu"
          @click="mobileNavVisible = true"
        >
          找题组
        </el-button>
        <div class="header-title-wrap" v-if="paper">
          <span class="header-title">{{ paper.title }}</span>
          <el-tag size="small" :type="paper.exam_type === 'cet4' ? 'primary' : 'warning'">
            {{ paper.exam_type.toUpperCase() }}
          </el-tag>
          <el-tag v-if="!auth.isAuthenticated" size="small" type="success" effect="plain">
            游客浏览
          </el-tag>
        </div>
      </div>

      <CetInkToolbar v-if="paper" />

      <el-space :size="8" wrap>
        <CetPaperZoomControl />
        <ThemeToggleButton />
        <el-tooltip content="开启后在试卷中直接标出各题参考答案（含听力原文），也可在左侧工具卡片查看答案总览" placement="bottom">
          <el-button
            size="small"
            :type="showAnswers ? 'success' : 'default'"
            :plain="!showAnswers"
            @click="showAnswers = !showAnswers"
          >
            {{ showAnswers ? '已显答案' : '显示答案' }}
          </el-button>
        </el-tooltip>

        <el-tooltip content="真实 CET 纸质卷不印刷听力题干，开启后可在浏览时辅助对照" placement="bottom">
          <el-button
            size="small"
            :type="showListeningStems ? 'primary' : 'default'"
            :plain="!showListeningStems"
            @click="showListeningStems = !showListeningStems"
          >
            {{ showListeningStems ? '已显听力题干' : '显示听力题干' }}
          </el-button>
        </el-tooltip>

        <el-button size="small" plain :icon="Printer" :disabled="!paper" @click="pdfDialogVisible = true">
          导出 PDF
        </el-button>

        <el-button
          type="primary"
          plain
          size="small"
          :icon="VideoPlay"
          :loading="starting"
          :disabled="!paper"
          @click="startPractice(false)"
        >
          做题评分
        </el-button>

        <el-button
          type="primary"
          size="small"
          :icon="Timer"
          :loading="starting"
          :disabled="!paper"
          @click="startPractice(true)"
        >
          限时模考
        </el-button>
      </el-space>
    </header>

    <!-- Dynamic Contextual Sub-Bar -->
    <CetContextSubBar
      v-if="paper"
      :active-item="activeItem"
      @jump-question="jumpToQuestion"
      @jump-element="scrollToElement"
      @play-listening="handlePlayListeningGroup"
    />

    <!-- Continuous Two-Column Layout: Sticky Quick Group Navigator + CET Paper Sheet -->
    <div
      v-if="paper"
      class="cet-workspace-body"
      :style="{ paddingRight: paperZoom.workspaceRightPadding }"
    >
      <aside class="cet-nav-column no-print">
        <CetPaperNavigator
          :items="paper.items"
          :exam-type="paper.exam_type"
          mode="browse"
          :active-group-id="activeGroupId"
          v-model:show-answers="showAnswers"
          @jump-group="jumpToGroup"
          @jump-question="jumpToQuestion"
          @jump-part="jumpToPart"
        />
      </aside>

      <main class="cet-sheet-column">
        <CetPaperSheet
          :title="paper.title"
          :exam-type="paper.exam_type"
          :year="paper.year"
          :month="paper.month"
          :set-number="paper.set_number"
          :time-limit-sec="paper.time_limit_sec"
          :items="paper.items"
          mode="browse"
          :show-listening-stems="showListeningStems"
          :show-answers="showAnswers"
          :print-options="printOptions"
          :active-audio-item-id="activeAudioItemId"
          :active-audio-sec="audioSec"
          :ink-key="`paper:${paper.id}`"
          @attempt-answer="handleAttemptAnswer"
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
      v-if="paper"
      v-model="mobileNavVisible"
      title="快速找题组与题号索引"
      direction="ltr"
      size="320px"
      class="no-print"
    >
      <CetPaperNavigator
        :items="paper.items"
        :exam-type="paper.exam_type"
        mode="browse"
        :active-group-id="activeGroupId"
        v-model:show-answers="showAnswers"
        @jump-group="jumpToGroup"
        @jump-question="jumpToQuestion"
        @jump-part="jumpToPart"
      />
    </el-drawer>

    <PdfExportDialog
      v-if="paper"
      v-model:visible="pdfDialogVisible"
      v-model:options="printOptions"
      :paper-title="paper.title"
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
  max-width: 360px;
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
