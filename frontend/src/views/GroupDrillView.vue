<script setup lang="ts">
import { onMounted, ref, watch } from 'vue'
import { useRouter } from 'vue-router'
import { ElMessage } from 'element-plus'
import { Check, Headset, Plus, Search, VideoPlay, View } from '@element-plus/icons-vue'
import { groupsApi, sessionsApi } from '@/api'
import { useAuthStore } from '@/stores/auth'
import { useBuilderStore } from '@/stores/builder'
import {
  GROUP_TYPE_LABELS,
  type ExamType,
  type GroupFacets,
  type GroupListItem,
  type GroupType,
  type PracticeSessionItem,
} from '@/types'
import CetPaperSheet from '@/components/cet/CetPaperSheet.vue'
import CetPaperZoomControl from '@/components/cet/CetPaperZoomControl.vue'

const router = useRouter()
const auth = useAuthStore()
const builder = useBuilderStore()

const examType = ref<ExamType>('cet4')
const groupType = ref<GroupType | ''>('')
const subCategory = ref<string>('')
const yearFrom = ref<number | undefined>(undefined)
const yearTo = ref<number | undefined>(undefined)
const drillFilter = ref<string>('all')
const keyword = ref('')
const page = ref(1)
const pageSize = ref(15)
const total = ref(0)
const loading = ref(false)
const starting = ref(false)

const groups = ref<GroupListItem[]>([])
const facets = ref<GroupFacets | null>(null)
const checkedIds = ref<number[]>([])

// Guest-accessible group CET preview drawer
const previewVisible = ref(false)
const previewLoading = ref(false)
const previewItem = ref<PracticeSessionItem | null>(null)

async function fetchFacets() {
  facets.value = await groupsApi.facets(examType.value)
}

async function fetchGroups() {
  loading.value = true
  try {
    const res = await groupsApi.list({
      exam_type: examType.value,
      group_type: groupType.value || undefined,
      sub_category: subCategory.value || undefined,
      year_from: yearFrom.value,
      year_to: yearTo.value,
      drill_filter: auth.isAuthenticated ? drillFilter.value : 'all',
      keyword: keyword.value.trim() || undefined,
      page: page.value,
      page_size: pageSize.value,
    })
    groups.value = res.items
    total.value = res.total
  } finally {
    loading.value = false
  }
}

async function openGroupPreview(g: GroupListItem) {
  previewVisible.value = true
  previewLoading.value = true
  previewItem.value = null
  try {
    previewItem.value = await groupsApi.preview(g.id)
  } finally {
    previewLoading.value = false
  }
}

async function startDrill(groupIds: number[]) {
  if (groupIds.length === 0) {
    ElMessage.warning('请至少勾选 1 个题组')
    return
  }
  await auth.requireAuth(async () => {
    starting.value = true
    try {
      const session = await sessionsApi.create({
        mode: 'group_drill',
        exam_type: examType.value,
        group_ids: groupIds,
        is_timed: false,
      })
      router.push(`/practice/${session.id}`)
    } finally {
      starting.value = false
    }
  }, '请先登录账号，即可开始分题专项在线作答与自动评分。')
}

function toggleCheck(id: number) {
  const idx = checkedIds.value.indexOf(id)
  if (idx >= 0) checkedIds.value.splice(idx, 1)
  else checkedIds.value.push(id)
}

function handleToggleBasket(g: GroupListItem) {
  builder.examType = g.exam_type
  builder.toggleGroup(g)
}

watch(examType, () => {
  subCategory.value = ''
  page.value = 1
  checkedIds.value = []
  fetchFacets()
  fetchGroups()
})

watch([groupType, subCategory, yearFrom, yearTo, drillFilter], () => {
  page.value = 1
  fetchGroups()
})

onMounted(() => {
  fetchFacets()
  fetchGroups()
})
</script>

<template>
  <el-space direction="vertical" fill :size="18" style="width: 100%">
    <div class="page-head">
      <div>
        <h1 class="page-title">分题专项题库</h1>
        <el-text type="info">
          按题型、听力子分类与年份精准检索历年真题题组，支持游客免登录预览题面，登录后一键连刷评分
        </el-text>
      </div>
      <el-segmented
        v-model="examType"
        size="large"
        :options="[
          { label: 'CET-4 四级', value: 'cet4' },
          { label: 'CET-6 六级', value: 'cet6' },
        ]"
      />
    </div>

    <!-- Filter Card -->
    <el-card shadow="never" body-style="padding: 16px 20px">
      <el-space direction="vertical" fill :size="12" style="width: 100%">
        <el-space wrap :size="10">
          <el-select v-model="groupType" clearable placeholder="全部题型" style="width: 150px">
            <el-option
              v-for="(label, key) in GROUP_TYPE_LABELS"
              :key="key"
              :label="label"
              :value="key"
            />
          </el-select>

          <el-select
            v-if="facets && facets.sub_categories.length > 0"
            v-model="subCategory"
            clearable
            placeholder="子分类（新闻/讲座等）"
            style="width: 180px"
          >
            <el-option
              v-for="sc in facets.sub_categories"
              :key="sc.value"
              :label="`${sc.value} (${sc.count})`"
              :value="sc.value"
            />
          </el-select>

          <el-select v-model="yearFrom" clearable placeholder="起始年份" style="width: 120px">
            <el-option v-for="y in facets?.years || []" :key="y" :label="`${y}年`" :value="y" />
          </el-select>
          <el-text type="info" size="small">至</el-text>
          <el-select v-model="yearTo" clearable placeholder="结束年份" style="width: 120px">
            <el-option v-for="y in facets?.years || []" :key="y" :label="`${y}年`" :value="y" />
          </el-select>

          <el-select v-if="auth.isAuthenticated" v-model="drillFilter" style="width: 140px">
            <el-option label="全部状态" value="all" />
            <el-option label="仅未做题组" value="undone" />
            <el-option label="仅已做题组" value="done" />
            <el-option label="含错题题组" value="wrong" />
            <el-option label="含收藏题组" value="bookmarked" />
          </el-select>
        </el-space>

        <div class="search-row">
          <el-space wrap :size="10">
            <el-input
              v-model="keyword"
              placeholder="输入关键词检索标题或导语..."
              :prefix-icon="Search"
              clearable
              style="width: min(320px, 100%)"
              @keyup.enter="
                () => {
                  page = 1
                  fetchGroups()
                }
              "
              @clear="
                () => {
                  page = 1
                  fetchGroups()
                }
              "
            />
            <el-button
              type="primary"
              plain
              @click="
                () => {
                  page = 1
                  fetchGroups()
                }
              "
            >
              搜索
            </el-button>
          </el-space>

          <el-space :size="10">
            <el-tag type="info" effect="plain">匹配 {{ total }} 个题组</el-tag>
            <el-button
              v-if="checkedIds.length > 0"
              type="primary"
              :icon="VideoPlay"
              :loading="starting"
              @click="startDrill(checkedIds)"
            >
              连刷已勾选 ({{ checkedIds.length }})
            </el-button>
          </el-space>
        </div>
      </el-space>
    </el-card>

    <!-- Group Cards -->
    <div v-loading="loading" style="min-height: 200px">
      <el-space direction="vertical" fill :size="10" style="width: 100%">
        <el-card
          v-for="g in groups"
          :key="g.id"
          shadow="hover"
          body-style="padding: 14px 18px"
        >
          <div class="group-row">
            <div class="group-left">
              <el-checkbox
                :model-value="checkedIds.includes(g.id)"
                @change="toggleCheck(g.id)"
              />
              <div class="group-body">
                <el-space wrap :size="6">
                  <el-tag size="small" type="primary" effect="plain">
                    {{ GROUP_TYPE_LABELS[g.group_type] }}
                  </el-tag>
                  <el-tag v-if="g.sub_category" size="small" type="info" effect="plain">
                    {{ g.sub_category }}
                  </el-tag>
                  <el-text size="small" type="info">
                    {{ g.source_year }}年{{ g.source_month }}月 · {{ g.question_count }} 题
                  </el-text>
                  <el-tag v-if="g.has_audio" size="small" type="primary" effect="light">
                    <el-icon style="vertical-align: -2px; margin-right: 2px"><Headset /></el-icon>
                    {{ g.audio_duration_sec ? `${Math.round(g.audio_duration_sec)}s` : '含音频' }}
                  </el-tag>
                  <el-tag v-if="g.wrong_count > 0" size="small" type="danger" effect="light">
                    错题 {{ g.wrong_count }}
                  </el-tag>
                  <el-tag v-else-if="g.attempt_count > 0" size="small" type="success" effect="light">
                    已练 {{ g.attempt_count }} 次
                  </el-tag>
                </el-space>
                <div class="group-title" @click="openGroupPreview(g)">
                  {{ g.title || g.intro || `题组 #${g.id}` }}
                </div>
              </div>
            </div>

            <el-space wrap :size="8" style="flex-shrink: 0">
              <el-button size="small" plain :icon="View" @click="openGroupPreview(g)">
                预览题面
              </el-button>
              <el-button
                size="small"
                :type="builder.selectedIdSet.has(g.id) ? 'success' : 'default'"
                plain
                :icon="builder.selectedIdSet.has(g.id) ? Check : Plus"
                @click="handleToggleBasket(g)"
              >
                {{ builder.selectedIdSet.has(g.id) ? '已在组卷篮' : '加入组卷' }}
              </el-button>
              <el-button
                type="primary"
                size="small"
                :loading="starting"
                @click="startDrill([g.id])"
              >
                做题评分
              </el-button>
            </el-space>
          </div>
        </el-card>

        <el-empty v-if="!loading && groups.length === 0" description="当前筛选条件下没有题组" />
      </el-space>
    </div>

    <div v-if="total > pageSize" style="display: flex; justify-content: center">
      <el-pagination
        v-model:current-page="page"
        :page-size="pageSize"
        :total="total"
        background
        layout="prev, pager, next, total"
        @current-change="fetchGroups"
      />
    </div>

    <!-- Single Group CET Preview Drawer (Guest Accessible) -->
    <el-drawer
      v-model="previewVisible"
      title="题组 CET 卷面预览"
      size="min(920px, 95vw)"
      destroy-on-close
    >
      <div v-loading="previewLoading" style="min-height: 240px">
        <template v-if="previewItem">
          <div style="margin-bottom: 14px; display: flex; justify-content: space-between; align-items: center; gap: 10px">
            <CetPaperZoomControl />
            <el-button type="primary" :icon="VideoPlay" @click="startDrill([previewItem.group_id])">
              登录并练习此题组
            </el-button>
          </div>
          <CetPaperSheet
            :title="`${previewItem.exam_type.toUpperCase()} ${previewItem.source_year || ''}年${previewItem.source_month || ''}月 · ${GROUP_TYPE_LABELS[previewItem.group_type]}`"
            :exam-type="previewItem.exam_type"
            :items="[previewItem]"
            mode="browse"
            @attempt-answer="startDrill([previewItem.group_id])"
          />
        </template>
      </div>
    </el-drawer>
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

.search-row {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  justify-content: space-between;
  gap: 10px;
}

.group-row {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  justify-content: space-between;
  gap: 12px;
}

.group-left {
  display: flex;
  align-items: flex-start;
  gap: 12px;
  flex: 1;
  min-width: min(240px, 100%);
}

.group-body {
  flex: 1;
  min-width: 0;
}

.group-title {
  margin-top: 6px;
  font-size: 14px;
  font-weight: 600;
  color: var(--el-text-color-primary);
  cursor: pointer;
}

.group-title:hover {
  color: var(--el-color-primary);
}
</style>
