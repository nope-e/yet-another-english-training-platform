<script setup lang="ts">
import { onMounted, ref, watch } from 'vue'
import { useRouter } from 'vue-router'
import { Search, Timer, VideoPlay } from '@element-plus/icons-vue'
import { papersApi, sessionsApi } from '@/api'
import type { ExamType, PaperSummary } from '@/types'

const router = useRouter()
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

async function startPaper(paper: PaperSummary, isTimed: boolean) {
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
}

watch([examType, yearFilter], () => {
  page.value = 1
  fetchPapers()
})

onMounted(fetchPapers)
</script>

<template>
  <div class="space-y-6">
    <div class="flex flex-wrap items-center justify-between gap-4">
      <div>
        <h1 class="text-2xl font-bold text-slate-900">整卷真题库</h1>
        <p class="text-sm text-slate-500 mt-1">
          2015–2026 历年四六级完整真题，含写作、原声听力、三类阅读与翻译
        </p>
      </div>
      <el-segmented
        v-model="examType"
        size="large"
        :options="[
          { label: 'CET-4 大学英语四级', value: 'cet4' },
          { label: 'CET-6 大学英语六级', value: 'cet6' },
        ]"
      />
    </div>

    <!-- Filter Bar -->
    <div class="bg-white rounded-2xl border border-slate-200 p-4 flex flex-wrap items-center gap-3">
      <el-select
        v-model="yearFilter"
        clearable
        placeholder="按年份筛选"
        class="w-40"
      >
        <el-option v-for="y in yearOptions" :key="y" :label="`${y} 年`" :value="y" />
      </el-select>

      <el-input
        v-model="keyword"
        placeholder="搜索试卷标题（如 2026年6月）"
        class="w-72"
        clearable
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
      >
        <template #prefix>
          <el-icon><Search /></el-icon>
        </template>
      </el-input>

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

      <div class="ml-auto text-xs text-slate-500">共 {{ total }} 套真题</div>
    </div>

    <!-- Paper Cards Grid -->
    <div
      v-loading="loading"
      class="grid grid-cols-1 md:grid-cols-2 xl:grid-cols-3 gap-4 min-h-48"
    >
      <div
        v-for="p in papers"
        :key="p.id"
        class="bg-white rounded-2xl border border-slate-200 p-5 flex flex-col justify-between hover:border-indigo-300 hover:shadow-sm transition"
      >
        <div>
          <div class="flex items-center justify-between gap-2">
            <el-tag size="small" :type="p.exam_type === 'cet4' ? 'primary' : 'warning'">
              {{ p.exam_type.toUpperCase() }} · {{ p.year }}年{{ p.month }}月
            </el-tag>
            <el-tag v-if="p.best_scaled_score != null" size="small" type="success" effect="light">
              最高 {{ p.best_scaled_score }} 分
            </el-tag>
            <span v-else class="text-xs text-slate-400">未作答</span>
          </div>

          <h3 class="text-base font-bold text-slate-900 mt-3 leading-snug">{{ p.title }}</h3>

          <div class="mt-3 flex flex-wrap gap-3 text-xs text-slate-500">
            <span>{{ p.group_count }} 个题组</span>
            <span>·</span>
            <span>{{ p.question_count }} 题</span>
            <span>·</span>
            <span>{{ Math.round((p.time_limit_sec || 7500) / 60) }} 分钟</span>
            <span v-if="p.attempt_count > 0">· 已练 {{ p.attempt_count }} 次</span>
          </div>
        </div>

        <div class="mt-5 pt-4 border-t border-slate-100 flex items-center gap-2">
          <el-button
            v-if="p.last_session_status === 'in_progress' && p.last_session_id"
            type="success"
            size="small"
            class="flex-1"
            @click="router.push(`/practice/${p.last_session_id}`)"
          >
            继续上次作答
          </el-button>
          <template v-else>
            <el-button
              type="primary"
              size="small"
              class="flex-1"
              :loading="startingId === p.id"
              @click="startPaper(p, true)"
            >
              <el-icon class="mr-1"><Timer /></el-icon>
              限时模考
            </el-button>
            <el-button
              size="small"
              class="flex-1"
              :loading="startingId === p.id"
              @click="startPaper(p, false)"
            >
              <el-icon class="mr-1"><VideoPlay /></el-icon>
              自由练习
            </el-button>
          </template>
        </div>
      </div>
    </div>

    <div class="flex justify-center pt-2" v-if="total > pageSize">
      <el-pagination
        v-model:current-page="page"
        :page-size="pageSize"
        :total="total"
        background
        layout="prev, pager, next"
        @current-change="fetchPapers"
      />
    </div>
  </div>
</template>
