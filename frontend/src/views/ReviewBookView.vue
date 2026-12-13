<script setup lang="ts">
import { onMounted, ref, watch } from 'vue'
import { useRouter } from 'vue-router'
import { ElMessage } from 'element-plus'
import { Star, StarFilled, VideoPlay } from '@element-plus/icons-vue'
import { reviewApi } from '@/api'
import { useAuthStore } from '@/stores/auth'
import {
  GROUP_TYPE_LABELS,
  type ExamType,
  type GroupType,
  type ReviewQuestion,
} from '@/types'

const router = useRouter()
const auth = useAuthStore()

const activeTab = ref<'wrong' | 'bookmarked'>('wrong')
const examType = ref<ExamType | ''>('')
const groupType = ref<GroupType | ''>('')
const page = ref(1)
const pageSize = ref(15)
const total = ref(0)
const loading = ref(false)
const drilling = ref(false)
const items = ref<ReviewQuestion[]>([])
const noteDrafts = ref<Record<number, string>>({})

async function fetchList() {
  if (!auth.isAuthenticated) return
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

watch(
  () => auth.isAuthenticated,
  (loggedIn) => {
    if (loggedIn) fetchList()
  },
)

onMounted(fetchList)
</script>

<template>
  <el-card v-if="!auth.isAuthenticated" shadow="never">
    <el-result
      icon="info"
      title="登录后解锁个人错题本与收藏夹"
      sub-title="完成交卷评分后，答错题目会自动归集到错题本，并支持记录笔记与一键重练。"
    >
      <template #extra>
        <el-space :size="12">
          <el-button
            type="primary"
            @click="auth.openAuthDialog('登录账号管理个人错题本与收藏夹')"
          >
            立即登录 / 注册
          </el-button>
          <el-button plain @click="router.push('/papers')">去浏览真题试卷</el-button>
        </el-space>
      </template>
    </el-result>
  </el-card>

  <el-space v-else direction="vertical" fill :size="18" style="width: 100%">
    <div class="page-head">
      <div>
        <h1 class="page-title">错题本与收藏夹</h1>
        <el-text type="info">
          交卷答错的客观题会自动沉淀至错题本，支持记录复盘笔记与一键错题重练
        </el-text>
      </div>
      <el-button
        v-if="activeTab === 'wrong'"
        type="primary"
        :icon="VideoPlay"
        :loading="drilling"
        @click="startWrongDrill()"
      >
        错题一键重练（抽取 5 组）
      </el-button>
    </div>

    <el-card shadow="never">
      <div class="review-toolbar">
        <el-segmented
          v-model="activeTab"
          :options="[
            { label: '错题本', value: 'wrong' },
            { label: '我的收藏', value: 'bookmarked' },
          ]"
        />
        <el-space wrap :size="10">
          <el-select v-model="examType" clearable placeholder="全部级别" style="width: 120px">
            <el-option label="CET-4" value="cet4" />
            <el-option label="CET-6" value="cet6" />
          </el-select>
          <el-select v-model="groupType" clearable placeholder="全部题型" style="width: 140px">
            <el-option
              v-for="(label, key) in GROUP_TYPE_LABELS"
              :key="key"
              :label="label"
              :value="key"
            />
          </el-select>
        </el-space>
      </div>

      <el-divider style="margin: 14px 0" />

      <div v-loading="loading" style="min-height: 200px">
        <el-space direction="vertical" fill :size="14" style="width: 100%">
          <el-card
            v-for="q in items"
            :key="q.question_id"
            shadow="never"
          >
            <template #header>
              <div class="q-card-head">
                <el-space wrap :size="8">
                  <el-tag size="small" :type="q.exam_type === 'cet4' ? 'primary' : 'warning'">
                    {{ q.exam_type.toUpperCase() }}
                  </el-tag>
                  <el-tag size="small" effect="plain">{{ GROUP_TYPE_LABELS[q.group_type] }}</el-tag>
                  <el-text size="small" type="info">
                    {{ q.source_year }}年{{ q.source_month }}月 · 原卷第 {{ q.default_no ?? '-' }} 题
                  </el-text>
                  <el-tag size="small" type="danger" effect="light">
                    错 {{ q.wrong_count }} / 练 {{ q.attempt_count }} 次
                  </el-tag>
                </el-space>

                <el-space :size="8">
                  <el-button size="small" plain @click="startWrongDrill([q.group_id])">重练本题组</el-button>
                  <el-button
                    size="small"
                    circle
                    :type="q.is_bookmarked ? 'warning' : 'default'"
                    plain
                    @click="toggleBookmark(q)"
                  >
                    <el-icon>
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
                </el-space>
              </div>
            </template>

            <div class="exam-serif q-stem">{{ q.stem }}</div>

            <el-row v-if="q.options && q.options.length > 0" :gutter="8" style="margin: 10px 0">
              <el-col
                v-for="opt in q.options"
                :key="opt.label"
                :xs="24"
                :md="12"
                style="margin-bottom: 6px"
              >
                <el-tag
                  :type="opt.label === q.correct_answer ? 'success' : 'info'"
                  :effect="opt.label === q.correct_answer ? 'light' : 'plain'"
                  class="opt-tag exam-serif"
                >
                  <b>{{ opt.label }})</b> {{ opt.text }}
                </el-tag>
              </el-col>
            </el-row>

            <el-text size="small" type="success" tag="b">
              正确答案：{{ q.correct_answer || '主观题' }}
            </el-text>

            <el-divider style="margin: 12px 0" />

            <div class="note-row">
              <el-input
                v-model="noteDrafts[q.question_id]"
                type="textarea"
                :rows="2"
                placeholder="记录你的错因、同义替换或生词笔记..."
              />
              <el-button size="small" type="primary" plain @click="saveNote(q)">保存笔记</el-button>
            </div>
          </el-card>

          <el-empty
            v-if="!loading && items.length === 0"
            :description="activeTab === 'wrong' ? '错题本空空如也，继续保持！' : '还没有收藏的题目'"
          />
        </el-space>
      </div>

      <div v-if="total > pageSize" style="display: flex; justify-content: center; margin-top: 16px">
        <el-pagination
          v-model:current-page="page"
          :page-size="pageSize"
          :total="total"
          background
          layout="prev, pager, next, total"
          @current-change="fetchList"
        />
      </div>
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

.review-toolbar {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  justify-content: space-between;
  gap: 12px;
}

.q-card-head {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  justify-content: space-between;
  gap: 8px;
}

.q-stem {
  font-size: 15px;
  font-weight: 600;
  line-height: 1.65;
  color: var(--el-text-color-primary);
}

.opt-tag {
  width: 100%;
  height: auto;
  white-space: normal;
  justify-content: flex-start;
  padding: 6px 10px;
  line-height: 1.5;
}

.note-row {
  display: flex;
  align-items: flex-start;
  gap: 10px;
}

@media (max-width: 639px) {
  .note-row {
    flex-direction: column;
    align-items: stretch;
  }
}
</style>
