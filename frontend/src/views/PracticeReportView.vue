<script setup lang="ts">
import { computed, onMounted, ref } from 'vue'
import { useRoute, useRouter } from 'vue-router'
import { ElMessage } from 'element-plus'
import { ArrowLeft, Star, StarFilled } from '@element-plus/icons-vue'
import { reviewApi, sessionsApi } from '@/api'
import {
  GROUP_TYPE_LABELS,
  PRACTICE_MODE_LABELS,
  type PracticeQuestion,
  type SessionDetail,
} from '@/types'
import ListeningGroup from '@/components/practice/ListeningGroup.vue'
import BankedClozeGroup from '@/components/practice/BankedClozeGroup.vue'
import LongReadingGroup from '@/components/practice/LongReadingGroup.vue'
import CarefulReadingGroup from '@/components/practice/CarefulReadingGroup.vue'
import SubjectiveGroup from '@/components/practice/SubjectiveGroup.vue'

const route = useRoute()
const router = useRouter()
const sessionId = computed(() => Number(route.params.sessionId))

const loading = ref(false)
const session = ref<SessionDetail | null>(null)
const activeIdx = ref(0)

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

const currentItem = computed(() => session.value?.items[activeIdx.value] ?? null)

const accuracy = computed(() => {
  if (!session.value || session.value.total_questions <= 0) return 0
  return Math.round((session.value.correct_count / session.value.total_questions) * 1000) / 10
})

async function fetchReport() {
  loading.value = true
  try {
    session.value = await sessionsApi.detail(sessionId.value)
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

onMounted(fetchReport)
</script>

<template>
  <div class="min-h-screen bg-slate-50" v-loading="loading">
    <!-- Top Bar -->
    <header class="sticky top-0 z-20 bg-white border-b border-slate-200 px-6 h-16 flex items-center justify-between">
      <div class="flex items-center gap-3">
        <el-button text @click="router.push('/dashboard')">
          <el-icon class="mr-1"><ArrowLeft /></el-icon>
          返回看板
        </el-button>
        <div class="h-5 w-px bg-slate-200" />
        <span class="font-bold text-slate-900">
          {{ session?.paper_title || `练习报告 #${sessionId}` }}
        </span>
      </div>
      <div class="flex items-center gap-2">
        <el-button plain size="small" @click="router.push('/review')">查看错题本</el-button>
        <el-button type="primary" size="small" @click="router.push('/papers')">再练一套</el-button>
      </div>
    </header>

    <main v-if="session" class="max-w-7xl mx-auto p-6 space-y-6">
      <!-- Score Hero Card -->
      <div class="bg-gradient-to-r from-indigo-600 to-indigo-800 rounded-2xl p-6 text-white grid grid-cols-1 md:grid-cols-4 gap-6 items-center">
        <div>
          <div class="text-xs text-indigo-200 uppercase tracking-wider">
            {{ session.exam_type.toUpperCase() }} · {{ PRACTICE_MODE_LABELS[session.mode] }}
          </div>
          <div class="text-5xl font-extrabold mt-2">
            {{ session.scaled_score ?? '--' }}
            <span class="text-base font-normal text-indigo-200">/ 710</span>
          </div>
          <div class="text-xs text-indigo-200 mt-2">
            710 分制动态估分（完成写作/翻译自评后将更精准）
          </div>
        </div>

        <div class="bg-white/10 rounded-xl p-4">
          <div class="text-xs text-indigo-200">客观题正确率</div>
          <div class="text-2xl font-bold mt-1">{{ accuracy }}%</div>
          <div class="text-xs text-indigo-200 mt-1">
            对 {{ session.correct_count }} / 共 {{ session.total_questions }} 题
          </div>
        </div>

        <div class="bg-white/10 rounded-xl p-4">
          <div class="text-xs text-indigo-200">客观题折算得分</div>
          <div class="text-2xl font-bold mt-1">{{ session.objective_score ?? 0 }}</div>
          <div class="text-xs text-indigo-200 mt-1">
            满分 {{ session.section_scores?.objective_max ?? 497 }}
          </div>
        </div>

        <div class="bg-white/10 rounded-xl p-4">
          <div class="text-xs text-indigo-200">本次用时</div>
          <div class="text-2xl font-bold mt-1">{{ Math.max(1, Math.round(session.elapsed_sec / 60)) }} 分钟</div>
          <div class="text-xs text-indigo-200 mt-1">
            交卷时间 {{ session.submitted_at ? new Date(session.submitted_at).toLocaleTimeString() : '-' }}
          </div>
        </div>
      </div>

      <!-- Section Score Breakdown -->
      <div
        v-if="session.section_scores?.sections?.length"
        class="bg-white rounded-2xl border border-slate-200 p-5"
      >
        <h2 class="text-base font-bold text-slate-900 mb-3">各板块得分明细</h2>
        <div class="grid grid-cols-2 sm:grid-cols-3 lg:grid-cols-6 gap-3">
          <div
            v-for="sec in session.section_scores.sections"
            :key="sec.group_type"
            class="rounded-xl bg-slate-50 border border-slate-200 p-3.5"
          >
            <div class="text-xs font-semibold text-slate-600">
              {{ GROUP_TYPE_LABELS[sec.group_type] }}
            </div>
            <div class="text-lg font-bold text-slate-900 mt-1">
              {{ sec.earned_score }}
              <span class="text-xs font-normal text-slate-400">/ {{ sec.max_score }}</span>
            </div>
            <div class="text-xs text-slate-500 mt-0.5">得分率 {{ sec.accuracy }}%</div>
          </div>
        </div>
      </div>

      <!-- Group Review Switcher -->
      <div class="bg-white rounded-2xl border border-slate-200 p-4 flex items-center gap-2 overflow-x-auto">
        <button
          v-for="(it, idx) in session.items"
          :key="it.item_id"
          type="button"
          class="px-3 py-1.5 rounded-lg text-xs font-medium border transition cursor-pointer shrink-0"
          :class="
            activeIdx === idx
              ? 'bg-indigo-600 text-white border-indigo-600'
              : 'bg-slate-50 text-slate-700 border-slate-200 hover:border-indigo-300'
          "
          @click="activeIdx = idx"
        >
          {{ idx + 1 }}. {{ GROUP_TYPE_LABELS[it.group_type] }}
          <span v-if="it.sub_category">·{{ it.sub_category }}</span>
        </button>
      </div>

      <!-- Detailed Interactive Review -->
      <template v-if="currentItem">
        <ListeningGroup
          v-if="currentItem.group_type === 'listening'"
          :item="currentItem"
          :answers="answersMap"
          :review-mode="true"
        />
        <BankedClozeGroup
          v-else-if="currentItem.group_type === 'banked_cloze'"
          :item="currentItem"
          :answers="answersMap"
          :review-mode="true"
        />
        <LongReadingGroup
          v-else-if="currentItem.group_type === 'long_reading'"
          :item="currentItem"
          :answers="answersMap"
          :review-mode="true"
        />
        <CarefulReadingGroup
          v-else-if="currentItem.group_type === 'careful_reading'"
          :item="currentItem"
          :answers="answersMap"
          :review-mode="true"
        />
        <SubjectiveGroup
          v-else
          :item="currentItem"
          :session-id="session.id"
          :answers="answersMap"
          :review-mode="true"
          @graded="handleGraded"
        />

        <!-- Quick Bookmark / Wrong Book Controls for current group questions -->
        <div class="bg-white rounded-2xl border border-slate-200 p-5">
          <div class="text-sm font-bold text-slate-900 mb-3">本题组收藏与错题本标记</div>
          <div class="flex flex-wrap gap-2">
            <div
              v-for="q in currentItem.questions"
              :key="q.id"
              class="flex items-center gap-2 px-3 py-1.5 rounded-xl border text-xs"
              :class="
                q.is_correct === false
                  ? 'border-rose-200 bg-rose-50/50'
                  : 'border-slate-200 bg-slate-50'
              "
            >
              <span class="font-bold text-slate-700">
                Q{{ q.display_no ?? q.order_in_group }}
              </span>
              <el-button size="small" text @click="toggleBookmark(q)">
                <el-icon :class="q.is_bookmarked ? 'text-amber-500' : 'text-slate-400'">
                  <StarFilled v-if="q.is_bookmarked" />
                  <Star v-else />
                </el-icon>
                {{ q.is_bookmarked ? '已收藏' : '收藏' }}
              </el-button>
              <el-button
                v-if="q.question_type !== 'subjective'"
                size="small"
                text
                :type="q.is_in_wrong_book ? 'danger' : 'info'"
                @click="toggleWrongBook(q)"
              >
                {{ q.is_in_wrong_book ? '在错题本中' : '加入错题本' }}
              </el-button>
            </div>
          </div>
        </div>
      </template>
    </main>
  </div>
</template>
