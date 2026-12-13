<script setup lang="ts">
import { onMounted, ref, watch } from 'vue'
import { useRouter } from 'vue-router'
import { Document, Search, Timer, VideoPlay, View } from '@element-plus/icons-vue'
import { papersApi, sessionsApi } from '@/api'
import { useAuthStore } from '@/stores/auth'
import type { ExamType, PaperSummary } from '@/types'

const router = useRouter()
const auth = useAuthStore()

const examType = ref<ExamType>('cet4')
const yearFilter = ref<number | undefined>(undefined)
const keyword = ref('')
const page = ref(1)
const pageSize = ref(18)
const total = ref(0)
const loading = ref(false)
const startingId = ref<number | null>(null)
const papers = ref<PaperSummary[]>([])

const yearOptions = Array.from({ length: 12 }, (_, idx) => 2026 - idx)

async function fetchPapers() {
  loading.value = true
  try {
    const res = await papersApi.list({
      paper_type: 'official',
      exam_type: examType.value,
      year: yearFilter.value,
      keyword: keyword.value.trim() || undefined,
      page: page.value,
      page_size: pageSize.value,
    })
    papers.value = res.items
    total.value = res.total
  } finally {
    loading.value = false
  }
}

function browsePaper(paper: PaperSummary) {
  router.push(`/papers/${paper.id}`)
}

async function startPaper(paper: PaperSummary, isTimed: boolean) {
  await auth.requireAuth(async () => {
    startingId.value = paper.id
    try {
      const session = await sessionsApi.create({
        mode: 'full_paper',
        paper_id: paper.id,
        is_timed: isTimed,
      })
      router.push(`/practice/${session.id}`)
    } finally {
      startingId.value = null
    }
  }, `请先登录后开始《${paper.title}》的在线作答与 710 分制自动评分。`)
}

watch([examType, yearFilter], () => {
  page.value = 1
  fetchPapers()
})

watch(
  () => auth.isAuthenticated,
  () => {
    fetchPapers()
  },
)

onMounted(fetchPapers)
</script>

<template>
  <el-space direction="vertical" fill :size="18" style="width: 100%">
    <!-- Header Row -->
    <div class="page-head">
      <div>
        <h1 class="page-title">整卷真题库</h1>
        <el-text type="info">
          2015–2026 历年四六级完整真题 · 默认支持游客浏览仿 CET 原卷与 PDF 导出，登录后解锁在线做题与 710 分制评分
        </el-text>
      </div>
      <el-segmented
        v-model="examType"
        size="large"
        class="exam-segmented"
        :options="[
          { label: 'CET-4 大学英语四级', value: 'cet4' },
          { label: 'CET-6 大学英语六级', value: 'cet6' },
        ]"
      />
    </div>

    <!-- Filter Bar Card -->
    <el-card shadow="never" class="filter-card">
      <div class="filter-bar">
        <div class="filter-controls">
          <el-select v-model="yearFilter" clearable placeholder="按年份筛选" class="filter-year">
            <el-option v-for="y in yearOptions" :key="y" :label="`${y} 年`" :value="y" />
          </el-select>

          <el-input
            v-model="keyword"
            placeholder="搜索试卷标题（如 2026年6月）"
            :prefix-icon="Search"
            clearable
            class="filter-keyword"
            @keyup.enter="
              () => {
                page = 1
                fetchPapers()
              }
            "
            @clear="
              () => {
                page = 1
                fetchPapers()
              }
            "
          />

          <el-button
            type="primary"
            plain
            @click="
              () => {
                page = 1
                fetchPapers()
              }
            "
          >
            查询
          </el-button>
        </div>

        <el-tag type="info" effect="plain">共 {{ total }} 套真题</el-tag>
      </div>
    </el-card>

    <!-- Paper Cards Grid -->
    <div v-loading="loading" style="min-height: 220px">
      <el-row v-if="papers.length > 0" :gutter="16">
        <el-col
          v-for="p in papers"
          :key="p.id"
          :xs="24"
          :sm="12"
          :lg="8"
          style="margin-bottom: 16px"
        >
          <el-card shadow="hover" class="paper-card">
            <template #header>
              <div class="paper-card-top">
                <el-tag size="small" :type="p.exam_type === 'cet4' ? 'primary' : 'warning'">
                  {{ p.exam_type.toUpperCase() }} · {{ p.year }}年{{ p.month }}月
                </el-tag>
                <el-tag v-if="p.best_scaled_score != null" size="small" type="success" effect="light">
                  最高 {{ p.best_scaled_score }} 分
                </el-tag>
                <el-tag v-else-if="auth.isAuthenticated" size="small" type="info" effect="plain">
                  未作答
                </el-tag>
                <el-tag v-else size="small" type="success" effect="plain">
                  免登录可读
                </el-tag>
              </div>
            </template>

            <div class="paper-title" @click="browsePaper(p)">
              <el-icon style="margin-right: 6px; vertical-align: -2px" color="var(--el-color-primary)">
                <Document />
              </el-icon>
              {{ p.title }}
            </div>

            <el-descriptions :column="3" size="small" class="paper-meta">
              <el-descriptions-item label="题组">{{ p.group_count }}</el-descriptions-item>
              <el-descriptions-item label="题量">{{ p.question_count }} 题</el-descriptions-item>
              <el-descriptions-item label="时长">
                {{ Math.round((p.time_limit_sec || 7500) / 60) }} 分
              </el-descriptions-item>
            </el-descriptions>

            <el-divider style="margin: 12px 0" />

            <div class="paper-actions">
              <el-button type="primary" plain size="small" :icon="View" @click="browsePaper(p)">
                浏览试卷 / PDF
              </el-button>

              <el-button
                v-if="auth.isAuthenticated && p.last_session_status === 'in_progress' && p.last_session_id"
                type="success"
                size="small"
                @click="router.push(`/practice/${p.last_session_id}`)"
              >
                继续作答
              </el-button>
              <el-dropdown
                v-else
                split-button
                type="primary"
                size="small"
                :disabled="startingId === p.id"
                @click="startPaper(p, false)"
                @command="(cmd: string) => startPaper(p, cmd === 'timed')"
              >
                <el-icon style="margin-right: 4px"><VideoPlay /></el-icon>
                做题评分
                <template #dropdown>
                  <el-dropdown-menu>
                    <el-dropdown-item command="free" :icon="VideoPlay">自由练习并评分</el-dropdown-item>
                    <el-dropdown-item command="timed" :icon="Timer">限时全真模考</el-dropdown-item>
                  </el-dropdown-menu>
                </template>
              </el-dropdown>
            </div>
          </el-card>
        </el-col>
      </el-row>

      <el-empty v-else-if="!loading" description="当前筛选条件下没有真题试卷" />
    </div>

    <div v-if="total > pageSize" class="pagination-wrap">
      <el-pagination
        v-model:current-page="page"
        :page-size="pageSize"
        :total="total"
        :pager-count="5"
        background
        layout="prev, pager, next, total"
        @current-change="fetchPapers"
      />
    </div>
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

.filter-card :deep(.el-card__body) {
  padding: 16px 20px;
}

.filter-bar {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  justify-content: space-between;
  gap: 12px;
}

.filter-controls {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 10px;
  flex: 1;
  min-width: 0;
}

.filter-year {
  width: 140px;
}

.filter-keyword {
  width: 280px;
  max-width: 100%;
}

.exam-segmented {
  max-width: 100%;
}

.pagination-wrap {
  display: flex;
  justify-content: center;
  overflow-x: auto;
  padding: 4px 0;
}

.paper-card {
  height: 100%;
  display: flex;
  flex-direction: column;
}

.paper-card-top {
  display: flex;
  align-items: center;
  justify-content: space-between;
  flex-wrap: wrap;
  gap: 8px;
}

.paper-title {
  font-size: 15px;
  font-weight: 700;
  color: var(--el-text-color-primary);
  line-height: 1.5;
  min-height: 44px;
  cursor: pointer;
}

.paper-title:hover {
  color: var(--el-color-primary);
}

.paper-meta {
  margin-top: 10px;
}

.paper-actions {
  display: flex;
  align-items: center;
  justify-content: space-between;
  flex-wrap: wrap;
  gap: 8px;
}

@media (max-width: 767px) {
  .page-title {
    font-size: 19px;
  }

  .exam-segmented {
    width: 100%;
  }

  .exam-segmented :deep(.el-segmented__group) {
    width: 100%;
  }

  .exam-segmented :deep(.el-segmented__item) {
    flex: 1;
    padding: 0 8px;
    font-size: 13px;
  }

  .filter-card :deep(.el-card__body) {
    padding: 12px 14px;
  }

  .filter-year {
    width: 100%;
  }

  .filter-keyword {
    flex: 1;
    min-width: 160px;
    width: auto;
  }
}
</style>
