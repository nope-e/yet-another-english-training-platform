<script setup lang="ts">
import { onMounted, ref, watch } from 'vue'
import { useRouter } from 'vue-router'
import { ElMessage, ElMessageBox } from 'element-plus'
import {
  ArrowDown,
  ArrowUp,
  Delete,
  MagicStick,
  VideoPlay,
  View,
} from '@element-plus/icons-vue'
import { papersApi, sessionsApi } from '@/api'
import { useAuthStore } from '@/stores/auth'
import { useBuilderStore } from '@/stores/builder'
import { GROUP_TYPE_LABELS, type ExamType, type PaperSummary } from '@/types'

const router = useRouter()
const auth = useAuthStore()
const builder = useBuilderStore()

const activeTab = ref<'auto' | 'manual' | 'mine'>('auto')
const generating = ref(false)
const savingManual = ref(false)
const loadingMine = ref(false)
const myPapers = ref<PaperSummary[]>([])

const autoForm = ref({
  title: '',
  exam_type: 'cet4' as ExamType,
  template: 'standard_cet' as 'standard_cet' | 'reading_focus' | 'listening_focus' | 'custom_quota',
  year_from: 2018 as number | undefined,
  year_to: 2026 as number | undefined,
  exclude_done: false,
  time_limit_min: 125 as number | null,
  quota: {
    writing: 1,
    listening_a: 2,
    listening_b: 2,
    listening_c: 2,
    banked_cloze: 1,
    long_reading: 1,
    careful_reading: 2,
    translation: 1,
  },
})

const yearOptions = Array.from({ length: 12 }, (_, idx) => 2026 - idx)

const templateOptions = [
  {
    key: 'standard_cet',
    title: '标准四六级全卷',
    desc: '写作1 + 完整听力 + 三类阅读 + 翻译1（125分钟）',
  },
  {
    key: 'reading_focus',
    title: '阅读冲刺特训卷',
    desc: '选词填空1 + 长篇阅读1 + 仔细阅读2（40分钟）',
  },
  {
    key: 'listening_focus',
    title: '听力全套特训卷',
    desc: '完整 Section A / B / C 听力题组（30分钟）',
  },
  {
    key: 'custom_quota',
    title: '自定义各题型配额',
    desc: '自由设定每类题型抽取题组数量',
  },
] as const

async function fetchMyPapers() {
  if (!auth.isAuthenticated) {
    myPapers.value = []
    return
  }
  loadingMine.value = true
  try {
    const res = await papersApi.list({
      paper_type: 'custom',
      only_mine: true,
      page: 1,
      page_size: 50,
    })
    myPapers.value = res.items
  } finally {
    loadingMine.value = false
  }
}

async function handleAutoGenerate(startImmediately: boolean) {
  await auth.requireAuth(async () => {
    generating.value = true
    try {
      const paper = await papersApi.generateCustom({
        title: autoForm.value.title.trim() || undefined,
        exam_type: autoForm.value.exam_type,
        template: autoForm.value.template,
        year_from: autoForm.value.year_from,
        year_to: autoForm.value.year_to,
        exclude_done: autoForm.value.exclude_done,
        time_limit_sec: autoForm.value.time_limit_min ? autoForm.value.time_limit_min * 60 : null,
        quota: autoForm.value.template === 'custom_quota' ? autoForm.value.quota : undefined,
      })
      ElMessage.success(`已生成自主试卷：${paper.title}`)
      await fetchMyPapers()
      if (startImmediately) {
        const sess = await sessionsApi.create({
          mode: 'custom_paper',
          paper_id: paper.id,
          is_timed: Boolean(paper.time_limit_sec),
        })
        router.push(`/practice/${sess.id}`)
      } else {
        activeTab.value = 'mine'
      }
    } finally {
      generating.value = false
    }
  }, '请先登录账号，即可保存自主组卷并开始在线练习评分。')
}

async function handleSaveManual(startImmediately: boolean) {
  if (builder.selectedGroups.length === 0) {
    ElMessage.warning('选题篮为空，请先去「分题专项库」挑选题组加入组卷篮')
    return
  }
  await auth.requireAuth(async () => {
    const title =
      builder.title.trim() ||
      `${builder.examType.toUpperCase()} 手动自主组卷 · ${new Date().toLocaleDateString()}`
    savingManual.value = true
    try {
      const paper = await papersApi.createCustom({
        title,
        exam_type: builder.examType,
        time_limit_sec: builder.timeLimitMin ? builder.timeLimitMin * 60 : null,
        is_public: builder.isPublic,
        items: builder.selectedGroups.map((g, idx) => ({
          group_id: g.id,
          sort_order: idx + 1,
        })),
      })
      ElMessage.success(`自主组卷《${paper.title}》保存成功`)
      builder.clear()
      await fetchMyPapers()
      if (startImmediately) {
        const sess = await sessionsApi.create({
          mode: 'custom_paper',
          paper_id: paper.id,
          is_timed: Boolean(paper.time_limit_sec),
        })
        router.push(`/practice/${sess.id}`)
      } else {
        activeTab.value = 'mine'
      }
    } finally {
      savingManual.value = false
    }
  }, '请先登录账号，即可保存自定义试卷并开始在线作答评分。')
}

async function startCustomPaper(p: PaperSummary, isTimed: boolean) {
  await auth.requireAuth(async () => {
    const sess = await sessionsApi.create({
      mode: 'custom_paper',
      paper_id: p.id,
      is_timed: isTimed,
    })
    router.push(`/practice/${sess.id}`)
  })
}

async function deleteCustomPaper(p: PaperSummary) {
  await ElMessageBox.confirm(`确定删除自主组卷《${p.title}》吗？`, '删除确认', {
    type: 'warning',
  })
  await papersApi.deleteCustom(p.id)
  ElMessage.success('已删除')
  fetchMyPapers()
}

watch(
  () => auth.isAuthenticated,
  () => {
    fetchMyPapers()
  },
)

onMounted(fetchMyPapers)
</script>

<template>
  <el-space direction="vertical" fill :size="18" style="width: 100%">
    <div>
      <h1 class="page-title">自主组卷工坊</h1>
      <el-text type="info">
        支持按标准四六级模板 / 自定义配额一键随机组卷，或从题库自由挑选题组组装专属试卷，生成后支持 CET 卷面浏览、导出 PDF 与在线评分
      </el-text>
    </div>

    <el-card shadow="never">
      <el-tabs v-model="activeTab">
        <!-- Tab 1: Smart Auto Generate -->
        <el-tab-pane label="智能一键组卷" name="auto">
          <div style="max-width: 820px; padding-top: 8px">
            <el-form label-position="top">
              <el-row :gutter="16">
                <el-col :xs="24" :md="12">
                  <el-form-item label="考试级别">
                    <el-segmented
                      v-model="autoForm.exam_type"
                      :options="[
                        { label: 'CET-4 四级', value: 'cet4' },
                        { label: 'CET-6 六级', value: 'cet6' },
                      ]"
                    />
                  </el-form-item>
                </el-col>
                <el-col :xs="24" :md="12">
                  <el-form-item label="自定义卷名（留空自动生成）">
                    <el-input v-model="autoForm.title" placeholder="例如：考前阅读听力冲刺卷 #1" />
                  </el-form-item>
                </el-col>
              </el-row>

              <el-form-item label="选择组卷模板">
                <el-row :gutter="12" style="width: 100%">
                  <el-col
                    v-for="tpl in templateOptions"
                    :key="tpl.key"
                    :xs="24"
                    :sm="12"
                    style="margin-bottom: 10px"
                  >
                    <el-card
                      shadow="hover"
                      class="tpl-card"
                      :class="{ 'is-selected': autoForm.template === tpl.key }"
                      body-style="padding: 14px"
                      @click="autoForm.template = tpl.key"
                    >
                      <div class="tpl-title">{{ tpl.title }}</div>
                      <el-text size="small" type="info">{{ tpl.desc }}</el-text>
                    </el-card>
                  </el-col>
                </el-row>
              </el-form-item>

              <el-card
                v-if="autoForm.template === 'custom_quota'"
                shadow="never"
                style="margin-bottom: 16px; background: var(--el-fill-color-lighter)"
              >
                <el-row :gutter="12">
                  <el-col :xs="12" :sm="6" style="margin-bottom: 10px">
                    <el-form-item label="写作" style="margin-bottom: 0">
                      <el-input-number v-model="autoForm.quota.writing" :min="0" :max="3" size="small" />
                    </el-form-item>
                  </el-col>
                  <el-col :xs="12" :sm="6" style="margin-bottom: 10px">
                    <el-form-item label="听力 Sec A" style="margin-bottom: 0">
                      <el-input-number v-model="autoForm.quota.listening_a" :min="0" :max="5" size="small" />
                    </el-form-item>
                  </el-col>
                  <el-col :xs="12" :sm="6" style="margin-bottom: 10px">
                    <el-form-item label="听力 Sec B" style="margin-bottom: 0">
                      <el-input-number v-model="autoForm.quota.listening_b" :min="0" :max="5" size="small" />
                    </el-form-item>
                  </el-col>
                  <el-col :xs="12" :sm="6" style="margin-bottom: 10px">
                    <el-form-item label="听力 Sec C" style="margin-bottom: 0">
                      <el-input-number v-model="autoForm.quota.listening_c" :min="0" :max="5" size="small" />
                    </el-form-item>
                  </el-col>
                  <el-col :xs="12" :sm="6">
                    <el-form-item label="选词填空" style="margin-bottom: 0">
                      <el-input-number v-model="autoForm.quota.banked_cloze" :min="0" :max="4" size="small" />
                    </el-form-item>
                  </el-col>
                  <el-col :xs="12" :sm="6">
                    <el-form-item label="长篇阅读" style="margin-bottom: 0">
                      <el-input-number v-model="autoForm.quota.long_reading" :min="0" :max="4" size="small" />
                    </el-form-item>
                  </el-col>
                  <el-col :xs="12" :sm="6">
                    <el-form-item label="仔细阅读" style="margin-bottom: 0">
                      <el-input-number v-model="autoForm.quota.careful_reading" :min="0" :max="6" size="small" />
                    </el-form-item>
                  </el-col>
                  <el-col :xs="12" :sm="6">
                    <el-form-item label="翻译" style="margin-bottom: 0">
                      <el-input-number v-model="autoForm.quota.translation" :min="0" :max="3" size="small" />
                    </el-form-item>
                  </el-col>
                </el-row>
              </el-card>

              <el-row :gutter="16">
                <el-col :xs="24" :sm="10">
                  <el-form-item label="抽题年份范围">
                    <el-space :size="6">
                      <el-select v-model="autoForm.year_from" clearable placeholder="起" style="width: 110px">
                        <el-option v-for="y in yearOptions" :key="y" :label="y" :value="y" />
                      </el-select>
                      <el-text type="info">-</el-text>
                      <el-select v-model="autoForm.year_to" clearable placeholder="止" style="width: 110px">
                        <el-option v-for="y in yearOptions" :key="y" :label="y" :value="y" />
                      </el-select>
                    </el-space>
                  </el-form-item>
                </el-col>
                <el-col :xs="24" :sm="7">
                  <el-form-item label="限时（分钟）">
                    <el-input-number v-model="autoForm.time_limit_min" :min="5" :max="240" style="width: 100%" />
                  </el-form-item>
                </el-col>
                <el-col :xs="24" :sm="7">
                  <el-form-item label="抽题过滤">
                    <el-checkbox v-model="autoForm.exclude_done">优先排除已做题组</el-checkbox>
                  </el-form-item>
                </el-col>
              </el-row>
            </el-form>

            <el-space wrap :size="12" style="margin-top: 8px">
              <el-button
                type="primary"
                size="large"
                :icon="MagicStick"
                :loading="generating"
                @click="handleAutoGenerate(true)"
              >
                立即生成并开始做题
              </el-button>
              <el-button size="large" :loading="generating" @click="handleAutoGenerate(false)">
                仅保存至我的组卷
              </el-button>
            </el-space>
          </div>
        </el-tab-pane>

        <!-- Tab 2: Manual Basket -->
        <el-tab-pane :label="`手动选题篮 (${builder.selectedGroups.length})`" name="manual">
          <el-space direction="vertical" fill :size="14" style="width: 100%; padding-top: 8px">
            <el-card shadow="never" style="background: var(--el-fill-color-lighter)" body-style="padding: 14px">
              <div class="basket-toolbar">
                <el-space wrap :size="10">
                  <el-input v-model="builder.title" placeholder="输入自定义试卷标题" style="width: min(260px, 100%)" />
                  <el-select v-model="builder.examType" style="width: 110px">
                    <el-option label="CET-4" value="cet4" />
                    <el-option label="CET-6" value="cet6" />
                  </el-select>
                  <el-input-number v-model="builder.timeLimitMin" :min="5" :max="240" />
                  <el-text size="small" type="info">分钟</el-text>
                </el-space>
                <el-space :size="8">
                  <el-button @click="router.push('/drill')">去题库挑选题组</el-button>
                  <el-button
                    v-if="builder.selectedGroups.length > 0"
                    type="danger"
                    plain
                    @click="builder.clear()"
                  >
                    清空
                  </el-button>
                </el-space>
              </div>
            </el-card>

            <template v-if="builder.selectedGroups.length > 0">
              <el-text size="small" type="info">
                已选 {{ builder.selectedGroups.length }} 个题组，共 {{ builder.totalQuestions }} 题
              </el-text>

              <el-table :data="builder.selectedGroups" border stripe>
                <el-table-column type="index" label="#" width="52" align="center" />
                <el-table-column label="题型" width="110">
                  <template #default="{ row }">
                    <el-tag size="small" effect="plain">
                      {{ GROUP_TYPE_LABELS[row.group_type as keyof typeof GROUP_TYPE_LABELS] }}
                    </el-tag>
                  </template>
                </el-table-column>
                <el-table-column label="题组内容" min-width="260">
                  <template #default="{ row }">
                    {{ row.title || row.intro || `题组 #${row.id}` }}
                  </template>
                </el-table-column>
                <el-table-column label="来源 / 题量" width="160">
                  <template #default="{ row }">
                    {{ row.source_year }}年{{ row.source_month }}月 · {{ row.question_count }} 题
                  </template>
                </el-table-column>
                <el-table-column label="排序与操作" width="140" align="right">
                  <template #default="{ row, $index }">
                    <el-space :size="4">
                      <el-button
                        circle
                        size="small"
                        :icon="ArrowUp"
                        :disabled="$index === 0"
                        @click="builder.moveGroup($index, -1)"
                      />
                      <el-button
                        circle
                        size="small"
                        :icon="ArrowDown"
                        :disabled="$index === builder.selectedGroups.length - 1"
                        @click="builder.moveGroup($index, 1)"
                      />
                      <el-button
                        circle
                        size="small"
                        type="danger"
                        plain
                        :icon="Delete"
                        @click="builder.removeGroup(row.id)"
                      />
                    </el-space>
                  </template>
                </el-table-column>
              </el-table>

              <el-space wrap :size="12">
                <el-button
                  type="primary"
                  size="large"
                  :loading="savingManual"
                  @click="handleSaveManual(true)"
                >
                  保存并开始练习
                </el-button>
                <el-button size="large" :loading="savingManual" @click="handleSaveManual(false)">
                  仅保存试卷
                </el-button>
              </el-space>
            </template>

            <el-empty v-else description="选题篮还是空的，点击上方「去题库挑选题组」添加喜欢的题目吧" />
          </el-space>
        </el-tab-pane>

        <!-- Tab 3: My Custom Papers -->
        <el-tab-pane :label="`我的组卷 (${myPapers.length})`" name="mine">
          <div v-loading="loadingMine" style="padding-top: 8px">
            <el-result
              v-if="!auth.isAuthenticated"
              icon="info"
              title="登录后查看和管理你的自主组卷"
              sub-title="登录账号后可保存随机组卷与手动组卷，并随时浏览或重新模考"
            >
              <template #extra>
                <el-button type="primary" @click="auth.openAuthDialog('登录账号查看我的自主组卷')">
                  立即登录
                </el-button>
              </template>
            </el-result>

            <el-row v-else-if="myPapers.length > 0" :gutter="16">
              <el-col
                v-for="p in myPapers"
                :key="p.id"
                :xs="24"
                :md="12"
                style="margin-bottom: 14px"
              >
                <el-card shadow="hover">
                  <template #header>
                    <div class="mine-head">
                      <el-tag size="small" :type="p.exam_type === 'cet4' ? 'primary' : 'warning'">
                        {{ p.exam_type.toUpperCase() }} 自组卷
                      </el-tag>
                      <el-text size="small" type="info">
                        {{ new Date(p.created_at).toLocaleDateString() }}
                      </el-text>
                    </div>
                  </template>

                  <div class="mine-title">{{ p.title }}</div>
                  <el-space wrap :size="12" style="margin-top: 8px">
                    <el-text size="small" type="info">{{ p.group_count }} 个题组</el-text>
                    <el-text size="small" type="info">{{ p.question_count }} 题</el-text>
                    <el-text v-if="p.time_limit_sec" size="small" type="info">
                      限时 {{ Math.round(p.time_limit_sec / 60) }} 分钟
                    </el-text>
                    <el-tag v-if="p.best_scaled_score != null" size="small" type="success" effect="light">
                      最高 {{ p.best_scaled_score }} 分
                    </el-tag>
                  </el-space>

                  <el-divider style="margin: 12px 0" />

                  <div class="mine-actions">
                    <el-space :size="8">
                      <el-button size="small" plain :icon="View" @click="router.push(`/papers/${p.id}`)">
                        浏览 / PDF
                      </el-button>
                      <el-button type="primary" size="small" :icon="VideoPlay" @click="startCustomPaper(p, true)">
                        开始练习
                      </el-button>
                      <el-button size="small" plain @click="startCustomPaper(p, false)">不限时练</el-button>
                    </el-space>
                    <el-button size="small" type="danger" text @click="deleteCustomPaper(p)">
                      删除
                    </el-button>
                  </div>
                </el-card>
              </el-col>
            </el-row>

            <el-empty v-else description="你还没有创建过自主组卷，试试「智能一键组卷」吧" />
          </div>
        </el-tab-pane>
      </el-tabs>
    </el-card>
  </el-space>
</template>

<style scoped>
.page-title {
  margin: 0 0 4px;
  font-size: 22px;
  font-weight: 700;
  color: var(--el-text-color-primary);
}

.tpl-card {
  cursor: pointer;
  transition: border-color 0.15s;
}

.tpl-card.is-selected {
  border-color: var(--el-color-primary);
  background-color: var(--el-color-primary-light-9);
}

.tpl-title {
  font-size: 14px;
  font-weight: 700;
  color: var(--el-text-color-primary);
  margin-bottom: 4px;
}

.basket-toolbar {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  justify-content: space-between;
  gap: 10px;
}

.mine-head {
  display: flex;
  align-items: center;
  justify-content: space-between;
}

.mine-title {
  font-size: 15px;
  font-weight: 700;
  color: var(--el-text-color-primary);
}

.mine-actions {
  display: flex;
  align-items: center;
  justify-content: space-between;
  flex-wrap: wrap;
  gap: 8px;
}
</style>
