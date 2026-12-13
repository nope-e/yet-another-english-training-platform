<script setup lang="ts">
import { onMounted, ref, watch } from 'vue'
import { useRouter } from 'vue-router'
import { ElMessage } from 'element-plus'
import { Headset, Plus, Search, Check, VideoPlay } from '@element-plus/icons-vue'
import { groupsApi, sessionsApi } from '@/api'
import { useBuilderStore } from '@/stores/builder'
import {
  GROUP_TYPE_LABELS,
  type ExamType,
  type GroupFacets,
  type GroupListItem,
  type GroupType,
} from '@/types'

const router = useRouter()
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
      drill_filter: drillFilter.value,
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

async function startDrill(groupIds: number[]) {
  if (groupIds.length === 0) {
    ElMessage.warning('请至少勾选 1 个题组')
    return
  }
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
  <div class="space-y-6">
    <div class="flex flex-wrap items-center justify-between gap-4">
      <div>
        <h1 class="text-2xl font-bold text-slate-900">分题专项练习</h1>
        <p class="text-sm text-slate-500 mt-1">
          从 1,598 个去重真题题组中按题型、听力类别、年份和做题状态精准筛选，支持单练、多选连刷或加入自主组卷篮
        </p>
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

    <!-- Filter Panel -->
    <div class="bg-white rounded-2xl border border-slate-200 p-5 space-y-4">
      <div class="flex flex-wrap items-center gap-3">
        <el-select v-model="groupType" clearable placeholder="全部题型" class="w-40">
          <el-option
            v-for="(label, key) in GROUP_TYPE_LABELS"
            :key="key"
            :label="label"
            :value="key"
          />
        </el-select>

        <el-select
          v-model="subCategory"
          clearable
          placeholder="子分类（如新闻/讲座）"
          class="w-44"
          v-if="facets && facets.sub_categories.length > 0"
        >
          <el-option
            v-for="sc in facets.sub_categories"
            :key="sc.value"
            :label="`${sc.value} (${sc.count})`"
            :value="sc.value"
          />
        </el-select>

        <el-select v-model="yearFrom" clearable placeholder="起始年份" class="w-32">
          <el-option v-for="y in facets?.years || []" :key="y" :label="`${y}年`" :value="y" />
        </el-select>
        <span class="text-slate-400 text-xs">至</span>
        <el-select v-model="yearTo" clearable placeholder="结束年份" class="w-32">
          <el-option v-for="y in facets?.years || []" :key="y" :label="`${y}年`" :value="y" />
        </el-select>

        <el-select v-model="drillFilter" class="w-36">
          <el-option label="全部状态" value="all" />
          <el-option label="仅未做题组" value="undone" />
          <el-option label="仅已做题组" value="done" />
          <el-option label="含错题题组" value="wrong" />
          <el-option label="含收藏题组" value="bookmarked" />
        </el-select>
      </div>

      <div class="flex flex-wrap items-center gap-3">
        <el-input
          v-model="keyword"
          placeholder="输入关键词检索标题或导语..."
          class="w-80"
          clearable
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
              fetchGroups()
            }
          "
        >
          搜索
        </el-button>

        <div class="ml-auto flex items-center gap-3">
          <span class="text-xs text-slate-500">匹配 {{ total }} 个题组</span>
          <el-button
            v-if="checkedIds.length > 0"
            type="primary"
            :loading="starting"
            @click="startDrill(checkedIds)"
          >
            <el-icon class="mr-1"><VideoPlay /></el-icon>
            连刷已勾选 ({{ checkedIds.length }})
          </el-button>
        </div>
      </div>
    </div>

    <!-- Group List -->
    <div v-loading="loading" class="space-y-3 min-h-48">
      <div
        v-for="g in groups"
        :key="g.id"
        class="bg-white rounded-xl border border-slate-200 p-4 flex flex-wrap items-center justify-between gap-4 hover:border-indigo-300 transition"
      >
        <div class="flex items-start gap-3 flex-1 min-w-0">
          <el-checkbox
            :model-value="checkedIds.includes(g.id)"
            @change="toggleCheck(g.id)"
            class="mt-1"
          />
          <div class="min-w-0 flex-1">
            <div class="flex flex-wrap items-center gap-2">
              <el-tag size="small" type="primary" effect="plain">
                {{ GROUP_TYPE_LABELS[g.group_type] }}
              </el-tag>
              <el-tag v-if="g.sub_category" size="small" type="info" effect="plain">
                {{ g.sub_category }}
              </el-tag>
              <span class="text-xs text-slate-400">
                {{ g.source_year }}年{{ g.source_month }}月 · {{ g.question_count }} 题
              </span>
              <span
                v-if="g.has_audio"
                class="inline-flex items-center gap-1 text-xs text-indigo-600 bg-indigo-50 px-2 py-0.5 rounded-full"
              >
                <el-icon><Headset /></el-icon>
                {{ g.audio_duration_sec ? `${Math.round(g.audio_duration_sec)}s` : '含音频' }}
              </span>
              <el-tag v-if="g.wrong_count > 0" size="small" type="danger" effect="light">
                错题 {{ g.wrong_count }}
              </el-tag>
              <el-tag v-else-if="g.attempt_count > 0" size="small" type="success" effect="light">
                已练 {{ g.attempt_count }} 次
              </el-tag>
            </div>
            <div class="text-sm font-medium text-slate-800 mt-1.5 line-clamp-2">
              {{ g.title || g.intro || `题组 #${g.id}` }}
            </div>
          </div>
        </div>

        <div class="flex items-center gap-2 shrink-0">
          <el-button
            size="small"
            :type="builder.selectedIdSet.has(g.id) ? 'success' : 'default'"
            plain
            @click="handleToggleBasket(g)"
          >
            <el-icon class="mr-1">
              <Check v-if="builder.selectedIdSet.has(g.id)" />
              <Plus v-else />
            </el-icon>
            {{ builder.selectedIdSet.has(g.id) ? '已在组卷篮' : '加入组卷' }}
          </el-button>
          <el-button type="primary" size="small" :loading="starting" @click="startDrill([g.id])">
            立即练习
          </el-button>
        </div>
      </div>

      <el-empty v-if="!loading && groups.length === 0" description="当前筛选条件下没有题组" />
    </div>

    <div class="flex justify-center pt-2" v-if="total > pageSize">
      <el-pagination
        v-model:current-page="page"
        :page-size="pageSize"
        :total="total"
        background
        layout="prev, pager, next"
        @current-change="fetchGroups"
      />
    </div>
  </div>
</template>
