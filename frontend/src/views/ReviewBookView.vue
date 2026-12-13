<script setup lang="ts">
import { onMounted, ref, watch } from 'vue'
import { useRouter } from 'vue-router'
import { ElMessage } from 'element-plus'
import { Star, StarFilled, VideoPlay } from '@element-plus/icons-vue'
import { reviewApi } from '@/api'
import {
  GROUP_TYPE_LABELS,
  type ExamType,
  type GroupType,
  type ReviewQuestion,
} from '@/types'

const router = useRouter()
const activeTab = ref<'wrong' | 'bookmarked'>('wrong')
const examType = ref<ExamType | ''>('')
const groupType = ref<GroupType | ''>('')
const page = ref(1)
const pageSize = ref(15)
const total = ref(0)
const loading = ref(false)
const drilling = ref(false)
const items = ref<ReviewQuestion[]>([])

// Local draft notes keyed by question_id
const noteDrafts = ref<Record<number, string>>({})

async function fetchList() {
  loading.value = true
  try {
    const res = await reviewApi.list({
      tab: activeTab.value,
      exam_type: examType.value || undefined,
      group_type: groupType.value || undefined,
      page: page.value,
      page_size: pageSize.value,
    })
    items.value = res.items
    total.value = res.total
    const drafts: Record<number, string> = {}
    for (const q of res.items) {
      drafts[q.question_id] = q.user_note || ''
    }
    noteDrafts.value = drafts
  } finally {
    loading.value = false
  }
}

async function removeFromWrongBook(q: ReviewQuestion) {
  await reviewApi.update(q.question_id, { is_in_wrong_book: false })
  ElMessage.success('已移出错题本')
  fetchList()
}

async function toggleBookmark(q: ReviewQuestion) {
  const next = !q.is_bookmarked
  await reviewApi.update(q.question_id, { is_bookmarked: next })
  q.is_bookmarked = next
  ElMessage.success(next ? '已加入收藏夹' : '已取消收藏')
  if (activeTab.value === 'bookmarked' && !next) fetchList()
}

async function saveNote(q: ReviewQuestion) {
  await reviewApi.update(q.question_id, { user_note: noteDrafts.value[q.question_id] ?? '' })
  q.user_note = noteDrafts.value[q.question_id] || null
  ElMessage.success('个人笔记已保存')
}

async function startWrongDrill(groupIds?: number[]) {
  drilling.value = true
  try {
    const sess = await reviewApi.startWrongDrill({
      exam_type: examType.value || undefined,
      group_type: groupType.value || undefined,
      group_ids: groupIds,
      limit: 5,
    })
    router.push(`/practice/${sess.id}`)
  } finally {
    drilling.value = false
  }
}

watch([activeTab, examType, groupType], () => {
  page.value = 1
  fetchList()
})

onMounted(fetchList)
</script>

<template>
  <div class="space-y-6">
    <div class="flex flex-wrap items-center justify-between gap-4">
      <div>
        <h1 class="text-2xl font-bold text-slate-900">错题本与收藏夹</h1>
        <p class="text-sm text-slate-500 mt-1">
          交卷答错的客观题会自动沉淀至错题本，支持记录个人复盘笔记与一键错题重练
        </p>
      </div>
      <el-button
        v-if="activeTab === 'wrong'"
        type="primary"
        :loading="drilling"
        @click="startWrongDrill()"
      >
        <el-icon class="mr-1"><VideoPlay /></el-icon>
        错题一键重练（抽取 5 组）
      </el-button>
    </div>

    <div class="bg-white rounded-2xl border border-slate-200 p-5">
      <div class="flex flex-wrap items-center justify-between gap-4 border-b border-slate-100 pb-4 mb-4">
        <el-segmented
          v-model="activeTab"
          :options="[
            { label: '错题本', value: 'wrong' },
            { label: '我的收藏', value: 'bookmarked' },
          ]"
        />

        <div class="flex items-center gap-3">
          <el-select v-model="examType" clearable placeholder="全部级别" class="w-32">
            <el-option label="CET-4" value="cet4" />
            <el-option label="CET-6" value="cet6" />
          </el-select>
          <el-select v-model="groupType" clearable placeholder="全部题型" class="w-36">
            <el-option
              v-for="(label, key) in GROUP_TYPE_LABELS"
              :key="key"
              :label="label"
              :value="key"
            />
          </el-select>
        </div>
      </div>

      <div v-loading="loading" class="space-y-4 min-h-48">
        <div
          v-for="q in items"
          :key="q.question_id"
          class="border border-slate-200 rounded-xl p-5 space-y-3"
        >
          <div class="flex flex-wrap items-center justify-between gap-2">
            <div class="flex items-center gap-2">
              <el-tag size="small" :type="q.exam_type === 'cet4' ? 'primary' : 'warning'">
                {{ q.exam_type.toUpperCase() }}
              </el-tag>
              <el-tag size="small" effect="plain">{{ GROUP_TYPE_LABELS[q.group_type] }}</el-tag>
              <span class="text-xs text-slate-400">
                {{ q.source_year }}年{{ q.source_month }}月 · 原卷第 {{ q.default_no ?? '-' }} 题
              </span>
              <el-tag size="small" type="danger" effect="light">
                错 {{ q.wrong_count }} / 练 {{ q.attempt_count }} 次
              </el-tag>
            </div>

            <div class="flex items-center gap-2">
              <el-button size="small" plain @click="startWrongDrill([q.group_id])">重练本题组</el-button>
              <el-button size="small" circle @click="toggleBookmark(q)">
                <el-icon :class="q.is_bookmarked ? 'text-amber-500' : 'text-slate-400'">
                  <StarFilled v-if="q.is_bookmarked" />
                  <Star v-else />
                </el-icon>
              </el-button>
              <el-button
                v-if="q.is_in_wrong_book"
                size="small"
                type="success"
                plain
                @click="removeFromWrongBook(q)"
              >
                标记已掌握
              </el-button>
            </div>
          </div>

          <div class="text-sm font-medium text-slate-900 exam-serif leading-relaxed">
            {{ q.stem }}
          </div>

          <div v-if="q.options && q.options.length > 0" class="grid grid-cols-1 md:grid-cols-2 gap-2">
            <div
              v-for="opt in q.options"
              :key="opt.label"
              class="text-xs px-3 py-2 rounded-lg border"
              :class="
                opt.label === q.correct_answer
                  ? 'bg-emerald-50 border-emerald-300 text-emerald-800 font-medium'
                  : 'bg-slate-50 border-slate-200 text-slate-600'
              "
            >
              <span class="font-bold mr-1.5">{{ opt.label }})</span>{{ opt.text }}
            </div>
          </div>

          <div class="text-xs text-emerald-700 font-semibold">
            正确答案：{{ q.correct_answer || '主观题' }}
          </div>

          <div class="flex items-start gap-2 pt-2 border-t border-slate-100">
            <el-input
              v-model="noteDrafts[q.question_id]"
              type="textarea"
              :rows="2"
              placeholder="记录你的错因、同义替换或生词笔记..."
            />
            <el-button size="small" type="primary" plain @click="saveNote(q)">保存笔记</el-button>
          </div>
        </div>

        <el-empty
          v-if="!loading && items.length === 0"
          :description="activeTab === 'wrong' ? '错题本空空如也，继续保持！' : '还没有收藏的题目'"
        />
      </div>

      <div class="flex justify-center pt-4" v-if="total > pageSize">
        <el-pagination
          v-model:current-page="page"
          :page-size="pageSize"
          :total="total"
          background
          layout="prev, pager, next"
          @current-change="fetchList"
        />
      </div>
    </div>
  </div>
</template>
