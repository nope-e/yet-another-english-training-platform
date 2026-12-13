<script setup lang="ts">
import { onMounted, ref, watch } from 'vue'
import { useRouter } from 'vue-router'
import { analyticsApi, sessionsApi } from '@/api'
import {
  PRACTICE_MODE_LABELS,
  type AnalyticsOverview,
  type ExamType,
  type ScoreTrendPoint,
  type SessionSummary,
  type WeaknessItem,
} from '@/types'
import ScoreTrendChart from '@/components/charts/ScoreTrendChart.vue'
import WeaknessChart from '@/components/charts/WeaknessChart.vue'

const router = useRouter()
const examFilter = ref<ExamType | 'all'>('all')
const loading = ref(false)
const overview = ref<AnalyticsOverview | null>(null)
const trends = ref<ScoreTrendPoint[]>([])
const weakness = ref<WeaknessItem[]>([])
const recentSessions = ref<SessionSummary[]>([])

function formatMinutes(sec: number) {
  if (!sec) return '0 分钟'
  const mins = Math.round(sec / 60)
  if (mins < 60) return `${mins} 分钟`
  return `${(mins / 60).toFixed(1)} 小时`
}

async function fetchDashboard() {
  loading.value = true
  try {
    const et = examFilter.value === 'all' ? undefined : examFilter.value
    const [ov, tr, wk, sess] = await Promise.all([
      analyticsApi.overview(et),
      analyticsApi.trends(et),
      analyticsApi.weakness(et),
      sessionsApi.list({ exam_type: et, page: 1, page_size: 8 }),
    ])
    overview.value = ov
    trends.value = tr
    weakness.value = wk
    recentSessions.value = sess.items
  } finally {
    loading.value = false
  }
}

function openSession(s: SessionSummary) {
  if (s.status === 'submitted') {
    router.push(`/practice/${s.id}/report`)
  } else {
    router.push(`/practice/${s.id}`)
  }
}

watch(examFilter, fetchDashboard)
onMounted(fetchDashboard)
</script>

<template>
  <div class="space-y-6" v-loading="loading">
    <!-- Header -->
    <div class="flex flex-wrap items-center justify-between gap-4">
      <div>
        <h1 class="text-2xl font-bold text-slate-900">学习数据看板</h1>
        <p class="text-sm text-slate-500 mt-1">实时追踪你的四六级模考趋势、正确率与薄弱题型</p>
      </div>
      <el-segmented
        v-model="examFilter"
        :options="[
          { label: '全部级别', value: 'all' },
          { label: 'CET-4 四级', value: 'cet4' },
          { label: 'CET-6 六级', value: 'cet6' },
        ]"
      />
    </div>

    <!-- Quick Actions -->
    <div class="grid grid-cols-1 md:grid-cols-3 gap-4">
      <div
        class="bg-white rounded-2xl border border-slate-200 p-5 hover:border-indigo-300 hover:shadow-sm transition cursor-pointer"
        @click="router.push('/papers')"
      >
        <div class="text-xs font-semibold uppercase tracking-wider text-indigo-600">Full Paper</div>
        <div class="text-lg font-bold text-slate-900 mt-1">整卷真题模拟</div>
        <p class="text-xs text-slate-500 mt-1">152 套 2015–2026 四六级原卷，支持限时与自由练习</p>
      </div>
      <div
        class="bg-white rounded-2xl border border-slate-200 p-5 hover:border-emerald-300 hover:shadow-sm transition cursor-pointer"
        @click="router.push('/drill')"
      >
        <div class="text-xs font-semibold uppercase tracking-wider text-emerald-600">Group Drill</div>
        <div class="text-lg font-bold text-slate-900 mt-1">分题专项突破</div>
        <p class="text-xs text-slate-500 mt-1">按题型、听力子分类、年份、未做与错题精准刷题</p>
      </div>
      <div
        class="bg-white rounded-2xl border border-slate-200 p-5 hover:border-amber-300 hover:shadow-sm transition cursor-pointer"
        @click="router.push('/builder')"
      >
        <div class="text-xs font-semibold uppercase tracking-wider text-amber-600">Custom Builder</div>
        <div class="text-lg font-bold text-slate-900 mt-1">自主组卷工坊</div>
        <p class="text-xs text-slate-500 mt-1">自由选题排序或按配额一键随机抽取生成专属套卷</p>
      </div>
    </div>

    <!-- KPI Cards -->
    <div class="grid grid-cols-2 lg:grid-cols-4 gap-4" v-if="overview">
      <div class="bg-white rounded-2xl border border-slate-200 p-5">
        <div class="text-xs text-slate-500">平均 710 估分</div>
        <div class="text-3xl font-bold text-indigo-600 mt-2">
          {{ overview.average_scaled_score ?? '--' }}
        </div>
        <div class="text-xs text-slate-400 mt-2">
          最高分：{{ overview.best_scaled_score ?? '--' }}
        </div>
      </div>

      <div class="bg-white rounded-2xl border border-slate-200 p-5">
        <div class="text-xs text-slate-500">客观题总正确率</div>
        <div class="text-3xl font-bold text-emerald-600 mt-2">
          {{ overview.overall_accuracy }}%
        </div>
        <div class="text-xs text-slate-400 mt-2">
          累计作答 {{ overview.total_questions_answered }} 题
        </div>
      </div>

      <div class="bg-white rounded-2xl border border-slate-200 p-5">
        <div class="text-xs text-slate-500">完成练习次数</div>
        <div class="text-3xl font-bold text-slate-900 mt-2">
          {{ overview.submitted_sessions }}
        </div>
        <div class="text-xs text-slate-400 mt-2">
          总投入 {{ formatMinutes(overview.total_elapsed_sec) }}
        </div>
      </div>

      <div
        class="bg-white rounded-2xl border border-slate-200 p-5 cursor-pointer hover:border-rose-300 transition"
        @click="router.push('/review')"
      >
        <div class="text-xs text-slate-500">待攻克错题</div>
        <div class="text-3xl font-bold text-rose-500 mt-2">
          {{ overview.wrong_book_count }}
        </div>
        <div class="text-xs text-slate-400 mt-2">已收藏 {{ overview.bookmarked_count }} 题</div>
      </div>
    </div>

    <!-- Charts -->
    <div class="grid grid-cols-1 lg:grid-cols-2 gap-6">
      <div class="bg-white rounded-2xl border border-slate-200 p-6">
        <h2 class="text-base font-bold text-slate-900 mb-3">710 分制估分趋势</h2>
        <ScoreTrendChart v-if="trends.length > 0" :points="trends" />
        <el-empty v-else description="完成首次交卷后将自动绘制估分曲线" :image-size="80" />
      </div>

      <div class="bg-white rounded-2xl border border-slate-200 p-6">
        <h2 class="text-base font-bold text-slate-900 mb-3">各题型正确率诊断（由低到高）</h2>
        <WeaknessChart v-if="weakness.length > 0" :items="weakness" />
        <el-empty v-else description="暂无作答统计，去刷一套题看看薄弱项吧" :image-size="80" />
      </div>
    </div>

    <!-- Recent Sessions -->
    <div class="bg-white rounded-2xl border border-slate-200 p-6">
      <div class="flex items-center justify-between mb-4">
        <h2 class="text-base font-bold text-slate-900">最近练习记录</h2>
      </div>
      <el-table :data="recentSessions" v-if="recentSessions.length > 0" stripe>
        <el-table-column label="练习内容" min-width="240">
          <template #default="{ row }">
            <div class="font-medium text-slate-800">
              {{ row.paper_title || `分题专项练习 #${row.id}` }}
            </div>
            <div class="text-xs text-slate-400 mt-0.5">
              {{ new Date(row.started_at).toLocaleString() }}
            </div>
          </template>
        </el-table-column>
        <el-table-column label="模式" width="110">
          <template #default="{ row }">
            <el-tag size="small" effect="plain">{{ PRACTICE_MODE_LABELS[row.mode as keyof typeof PRACTICE_MODE_LABELS] }}</el-tag>
          </template>
        </el-table-column>
        <el-table-column label="级别" width="90">
          <template #default="{ row }">
            <el-tag size="small" :type="row.exam_type === 'cet4' ? 'primary' : 'warning'">
              {{ row.exam_type.toUpperCase() }}
            </el-tag>
          </template>
        </el-table-column>
        <el-table-column label="成绩 / 状态" width="160">
          <template #default="{ row }">
            <template v-if="row.status === 'submitted'">
              <span class="font-bold text-indigo-600">{{ row.scaled_score ?? '--' }} 分</span>
              <span class="text-xs text-slate-400 ml-2">
                ({{ row.correct_count }}/{{ row.total_questions }})
              </span>
            </template>
            <el-tag v-else-if="row.status === 'in_progress'" type="success" size="small">进行中</el-tag>
            <el-tag v-else type="info" size="small">已放弃</el-tag>
          </template>
        </el-table-column>
        <el-table-column label="操作" width="130" align="right">
          <template #default="{ row }">
            <el-button
              v-if="row.status === 'in_progress'"
              type="primary"
              size="small"
              @click="openSession(row)"
            >
              继续作答
            </el-button>
            <el-button
              v-else-if="row.status === 'submitted'"
              type="primary"
              plain
              size="small"
              @click="openSession(row)"
            >
              查看报告
            </el-button>
          </template>
        </el-table-column>
      </el-table>
      <el-empty v-else description="还没有练习记录，去选择一套真题开始吧" :image-size="72" />
    </div>
  </div>
</template>
