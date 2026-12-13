<script setup lang="ts">
import { computed, onBeforeUnmount, onMounted, ref } from 'vue'
import { useRoute, useRouter } from 'vue-router'
import { ElMessage, ElMessageBox } from 'element-plus'
import { ArrowLeft, ArrowRight, Grid, Timer, Check } from '@element-plus/icons-vue'
import { usePracticeStore } from '@/stores/practice'
import { GROUP_TYPE_LABELS, PRACTICE_MODE_LABELS } from '@/types'
import ListeningGroup from '@/components/practice/ListeningGroup.vue'
import BankedClozeGroup from '@/components/practice/BankedClozeGroup.vue'
import LongReadingGroup from '@/components/practice/LongReadingGroup.vue'
import CarefulReadingGroup from '@/components/practice/CarefulReadingGroup.vue'
import SubjectiveGroup from '@/components/practice/SubjectiveGroup.vue'
import AnswerSheetDrawer from '@/components/practice/AnswerSheetDrawer.vue'

const route = useRoute()
const router = useRouter()
const store = usePracticeStore()

const sheetVisible = ref(false)
const submitting = ref(false)
let clockInterval: ReturnType<typeof setInterval> | null = null

const sessionId = computed(() => Number(route.params.sessionId))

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
  router.push('/dashboard')
}

onMounted(async () => {
  const detail = await store.loadSession(sessionId.value)
  if (detail.status === 'submitted') {
    router.replace(`/practice/${detail.id}/report`)
    return
  }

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
  <div class="min-h-screen bg-slate-50 flex flex-col" v-loading="store.loading">
    <!-- Top Exam Sticky Header -->
    <header class="sticky top-0 z-30 bg-white border-b border-slate-200 px-4 lg:px-8 h-16 flex items-center justify-between gap-4">
      <div class="flex items-center gap-3 min-w-0">
        <el-button text @click="handleBack">
          <el-icon class="mr-1"><ArrowLeft /></el-icon>
          暂存退出
        </el-button>
        <div class="h-5 w-px bg-slate-200" />
        <div class="min-w-0">
          <div class="text-sm font-bold text-slate-900 truncate">
            {{ store.session?.paper_title || `分题专项练习 #${sessionId}` }}
          </div>
          <div class="text-xs text-slate-400 flex items-center gap-2">
            <span v-if="store.session">
              {{ store.session.exam_type.toUpperCase() }} ·
              {{ PRACTICE_MODE_LABELS[store.session.mode] }}
            </span>
            <span>·</span>
            <span>已答 {{ store.answeredCount }} / {{ store.totalQuestionSlots }}</span>
            <span v-if="store.saving" class="text-indigo-500">自动保存中...</span>
            <span v-else-if="store.lastSavedAt" class="text-emerald-600">
              已保存 {{ store.lastSavedAt }}
            </span>
          </div>
        </div>
      </div>

      <div class="flex items-center gap-3 shrink-0">
        <div
          class="flex items-center gap-1.5 px-3 py-1.5 rounded-xl font-mono text-sm font-bold"
          :class="
            isLowTime ? 'bg-rose-50 text-rose-600' : 'bg-slate-100 text-slate-800'
          "
        >
          <el-icon><Timer /></el-icon>
          <span>{{ timerText }}</span>
        </div>

        <el-button plain @click="sheetVisible = true">
          <el-icon class="mr-1"><Grid /></el-icon>
          答题卡
        </el-button>

        <el-button type="primary" :loading="submitting" @click="handleSubmit">
          <el-icon class="mr-1"><Check /></el-icon>
          交卷判分
        </el-button>
      </div>
    </header>

    <!-- Group Stepper Bar -->
    <div
      v-if="store.session && store.session.items.length > 1"
      class="bg-white border-b border-slate-100 px-4 lg:px-8 py-2.5 overflow-x-auto"
    >
      <div class="flex items-center gap-2 min-w-max">
        <button
          v-for="(it, idx) in store.session.items"
          :key="it.item_id"
          type="button"
          class="px-3 py-1.5 rounded-lg text-xs font-medium transition cursor-pointer border"
          :class="
            store.activeItemIndex === idx
              ? 'bg-indigo-600 text-white border-indigo-600 shadow-xs'
              : it.questions.every((q) => store.answers[q.id]?.trim())
                ? 'bg-emerald-50 text-emerald-700 border-emerald-200'
                : 'bg-slate-50 text-slate-600 border-slate-200 hover:border-indigo-300'
          "
          @click="store.activeItemIndex = idx"
        >
          {{ idx + 1 }}. {{ GROUP_TYPE_LABELS[it.group_type] }}
          <span v-if="it.sub_category" class="opacity-75">·{{ it.sub_category }}</span>
        </button>
      </div>
    </div>

    <!-- Active Group Workspace -->
    <main class="flex-1 max-w-7xl w-full mx-auto p-4 lg:p-6">
      <template v-if="store.currentItem && store.session">
        <ListeningGroup
          v-if="store.currentItem.group_type === 'listening'"
          :item="store.currentItem"
          :answers="store.answers"
          :flagged-ids="store.flaggedIds"
          :strict-mock="store.session.is_timed && store.session.mode === 'full_paper'"
          @answer="(qid, val) => store.setAnswer(qid, val)"
          @toggle-flag="(qid) => store.toggleFlag(qid)"
        />
        <BankedClozeGroup
          v-else-if="store.currentItem.group_type === 'banked_cloze'"
          :item="store.currentItem"
          :answers="store.answers"
          @answer="(qid, val) => store.setAnswer(qid, val)"
        />
        <LongReadingGroup
          v-else-if="store.currentItem.group_type === 'long_reading'"
          :item="store.currentItem"
          :answers="store.answers"
          @answer="(qid, val) => store.setAnswer(qid, val)"
        />
        <CarefulReadingGroup
          v-else-if="store.currentItem.group_type === 'careful_reading'"
          :item="store.currentItem"
          :answers="store.answers"
          :flagged-ids="store.flaggedIds"
          @answer="(qid, val) => store.setAnswer(qid, val)"
          @toggle-flag="(qid) => store.toggleFlag(qid)"
        />
        <SubjectiveGroup
          v-else
          :item="store.currentItem"
          :session-id="store.session.id"
          :answers="store.answers"
          @answer="(qid, val) => store.setAnswer(qid, val)"
        />

        <!-- Bottom Prev / Next Group Navigation -->
        <div class="mt-6 flex items-center justify-between pt-4 border-t border-slate-200">
          <el-button
            :disabled="store.activeItemIndex === 0"
            @click="store.activeItemIndex -= 1"
          >
            <el-icon class="mr-1"><ArrowLeft /></el-icon>
            上一题组
          </el-button>

          <span class="text-xs text-slate-400">
            第 {{ store.activeItemIndex + 1 }} / {{ store.session.items.length }} 题组
          </span>

          <el-button
            v-if="store.activeItemIndex < store.session.items.length - 1"
            type="primary"
            plain
            @click="store.activeItemIndex += 1"
          >
            下一题组
            <el-icon class="ml-1"><ArrowRight /></el-icon>
          </el-button>
          <el-button v-else type="primary" :loading="submitting" @click="handleSubmit">
            完成并交卷
          </el-button>
        </div>
      </template>
    </main>

    <AnswerSheetDrawer
      v-if="store.session"
      v-model:visible="sheetVisible"
      :items="store.session.items"
      :answers="store.answers"
      :flagged-ids="store.flaggedIds"
      :active-item-index="store.activeItemIndex"
      @jump="(i) => (store.activeItemIndex = i)"
    />
  </div>
</template>
