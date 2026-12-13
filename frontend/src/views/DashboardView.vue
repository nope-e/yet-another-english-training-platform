<script setup lang="ts">
import { onMounted, ref, watch } from 'vue'
import { useRouter } from 'vue-router'
import { analyticsApi, sessionsApi } from '@/api'
import { useAuthStore } from '@/stores/auth'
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
const auth = useAuthStore()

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
  if (!auth.isAuthenticated) return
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
watch(
  () => auth.isAuthenticated,
  (loggedIn) => {
    if (loggedIn) fetchDashboard()
  },
)
onMounted(fetchDashboard)
</script>

<template>
  <el-card v-if="!auth.isAuthenticated" shadow="never">
    <el-result
      icon="info"
      title="登录后开启个人学习数据看板"
      sub-title="游客可直接前往真题库浏览与导出 CET 试卷；登录账号后即可记录 710 分制估分趋势、各题型薄弱诊断与历史作答。"
    >
      <template #extra>
        <el-space :size="12">
          <el-button
            type="primary"
            @click="auth.openAuthDialog('登录账号查看你的 710 分制估分曲线与薄弱题型分析')"
          >
            立即登录 / 注册
          </el-button>
          <el-button plain @click="router.push('/papers')">先去浏览真题试卷</el-button>
        </el-space>
      </template>
    </el-result>
  </el-card>

  <el-space v-else direction="vertical" fill :size="18" style="width: 100%" v-loading="loading">
    <!-- Header -->
    <div class="page-head">
      <div>
        <h1 class="page-title">学习数据看板</h1>
        <el-text type="info">实时追踪你的四六级模考趋势、正确率与薄弱题型</el-text>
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
    <el-row :gutter="16" class="responsive-grid">
      <el-col :xs="24" :md="8" class="grid-col">
        <el-card shadow="hover" class="quick-card" @click="router.push('/papers')">
          <el-tag size="small" type="primary" effect="plain">Full Paper</el-tag>
          <div class="quick-title">整卷真题模拟</div>
          <el-text size="small" type="info">历年四六级原卷，支持仿 CET 浏览、导出 PDF 与限时模考</el-text>
        </el-card>
      </el-col>
      <el-col :xs="24" :md="8" class="grid-col">
        <el-card shadow="hover" class="quick-card" @click="router.push('/drill')">
          <el-tag size="small" type="success" effect="plain">Group Drill</el-tag>
          <div class="quick-title">分题专项突破</div>
          <el-text size="small" type="info">按题型、听力子分类、年份与错题精准刷题</el-text>
        </el-card>
      </el-col>
      <el-col :xs="24" :md="8" class="grid-col">
        <el-card shadow="hover" class="quick-card" @click="router.push('/builder')">
          <el-tag size="small" type="warning" effect="plain">Custom Builder</el-tag>
          <div class="quick-title">自主组卷工坊</div>
          <el-text size="small" type="info">自由选题排序或按配额一键随机生成专属套卷</el-text>
        </el-card>
      </el-col>
    </el-row>

    <!-- KPI Cards using Element Plus Statistic -->
    <el-row v-if="overview" :gutter="16" class="responsive-grid">
      <el-col :xs="12" :lg="6" class="grid-col">
        <el-card shadow="never">
          <el-statistic title="平均 710 估分" :value="overview.average_scaled_score ?? 0" :precision="1" />
          <el-text size="small" type="info">最高分：{{ overview.best_scaled_score ?? '--' }}</el-text>
        </el-card>
      </el-col>
      <el-col :xs="12" :lg="6" class="grid-col">
        <el-card shadow="never">
          <el-statistic title="客观题总正确率" :value="overview.overall_accuracy" :precision="1" suffix="%" />
          <el-text size="small" type="info">累计作答 {{ overview.total_questions_answered }} 题</el-text>
        </el-card>
      </el-col>
      <el-col :xs="12" :lg="6" class="grid-col">
        <el-card shadow="never">
          <el-statistic title="完成练习次数" :value="overview.submitted_sessions" suffix="次" />
          <el-text size="small" type="info">总投入 {{ formatMinutes(overview.total_elapsed_sec) }}</el-text>
        </el-card>
      </el-col>
      <el-col :xs="12" :lg="6" class="grid-col">
        <el-card shadow="hover" class="quick-card" @click="router.push('/review')">
          <el-statistic title="待攻克错题" :value="overview.wrong_book_count" suffix="题" />
          <el-text size="small" type="info">已收藏 {{ overview.bookmarked_count }} 题</el-text>
        </el-card>
      </el-col>
    </el-row>

    <!-- Charts -->
    <el-row :gutter="16">
      <el-col :xs="24" :lg="12" style="margin-bottom: 16px">
        <el-card shadow="never" header="710 分制估分趋势">
          <ScoreTrendChart v-if="trends.length > 0" :points="trends" />
          <el-empty v-else description="完成首次交卷后将自动绘制估分曲线" :image-size="80" />
        </el-card>
      </el-col>
      <el-col :xs="24" :lg="12" style="margin-bottom: 16px">
        <el-card shadow="never" header="各题型正确率诊断（由低到高）">
          <WeaknessChart v-if="weakness.length > 0" :items="weakness" />
          <el-empty v-else description="暂无作答统计，去刷一套题看看薄弱项吧" :image-size="80" />
        </el-card>
      </el-col>
    </el-row>

    <!-- Recent Sessions -->
    <el-card shadow="never" header="最近练习记录">
      <el-table v-if="recentSessions.length > 0" :data="recentSessions" stripe>
        <el-table-column label="练习内容" min-width="240">
          <template #default="{ row }">
            <div style="font-weight: 600">
              {{ row.paper_title || `分题专项练习 #${row.id}` }}
            </div>
            <el-text size="small" type="info">
              {{ new Date(row.started_at).toLocaleString() }}
            </el-text>
          </template>
        </el-table-column>
        <el-table-column label="模式" width="110">
          <template #default="{ row }">
            <el-tag size="small" effect="plain">
              {{ PRACTICE_MODE_LABELS[row.mode as keyof typeof PRACTICE_MODE_LABELS] }}
            </el-tag>
          </template>
        </el-table-column>
        <el-table-column label="级别" width="90">
          <template #default="{ row }">
            <el-tag size="small" :type="row.exam_type === 'cet4' ? 'primary' : 'warning'">
              {{ row.exam_type.toUpperCase() }}
            </el-tag>
          </template>
        </el-table-column>
        <el-table-column label="成绩 / 状态" width="170">
          <template #default="{ row }">
            <template v-if="row.status === 'submitted'">
              <el-text type="primary" tag="b">{{ row.scaled_score ?? '--' }} 分</el-text>
              <el-text size="small" type="info" style="margin-left: 6px">
                ({{ row.correct_count }}/{{ row.total_questions }})
              </el-text>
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
    </el-card>
  </el-space>
</template>

<style scoped>
.page-head {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  justify-content: space-between;
  gap: 12px;
}

.page-title {
  margin: 0 0 4px;
  font-size: 22px;
  font-weight: 700;
  color: var(--el-text-color-primary);
}

.quick-card {
  cursor: pointer;
  height: 100%;
}

.quick-title {
  font-size: 16px;
  font-weight: 700;
  margin: 8px 0 4px;
  color: var(--el-text-color-primary);
}

.responsive-grid {
  row-gap: 12px;
}

@media (max-width: 767px) {
  .page-title {
    font-size: 19px;
  }
}
</style>
