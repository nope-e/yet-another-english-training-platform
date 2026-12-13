<script setup lang="ts">
import { onMounted, ref } from 'vue'
import { useRouter } from 'vue-router'
import { ElMessage, ElMessageBox } from 'element-plus'
import { ArrowDown, ArrowUp, Delete, MagicStick, VideoPlay } from '@element-plus/icons-vue'
import { papersApi, sessionsApi } from '@/api'
import { useBuilderStore } from '@/stores/builder'
import { GROUP_TYPE_LABELS, type ExamType, type PaperSummary } from '@/types'

const router = useRouter()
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

async function fetchMyPapers() {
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
}

async function handleSaveManual(startImmediately: boolean) {
  if (builder.selectedGroups.length === 0) {
    ElMessage.warning('选题篮为空，请先去「分题专项」挑选题组加入组卷篮')
    return
  }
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
}

async function startCustomPaper(p: PaperSummary, isTimed: boolean) {
  const sess = await sessionsApi.create({
    mode: 'custom_paper',
    paper_id: p.id,
    is_timed: isTimed,
  })
  router.push(`/practice/${sess.id}`)
}

async function deleteCustomPaper(p: PaperSummary) {
  await ElMessageBox.confirm(`确定删除自主组卷《${p.title}》吗？`, '删除确认', {
    type: 'warning',
  })
  await papersApi.deleteCustom(p.id)
  ElMessage.success('已删除')
  fetchMyPapers()
}

onMounted(fetchMyPapers)
</script>

<template>
  <div class="space-y-6">
    <div>
      <h1 class="text-2xl font-bold text-slate-900">自主组卷工坊</h1>
      <p class="text-sm text-slate-500 mt-1">
        支持按标准四六级模板/自定义配额一键随机组卷，或从题库自由挑选题组排序组装，保存后可随时模考与复练
      </p>
    </div>

    <el-tabs v-model="activeTab" class="bg-white rounded-2xl border border-slate-200 p-6">
      <!-- Tab 1: Smart Auto Generate -->
      <el-tab-pane label="智能一键组卷" name="auto">
        <div class="max-w-3xl space-y-6 pt-2">
          <el-form label-position="top">
            <div class="grid grid-cols-1 md:grid-cols-2 gap-4">
              <el-form-item label="考试级别">
                <el-segmented
                  v-model="autoForm.exam_type"
                  :options="[
                    { label: 'CET-4 四级', value: 'cet4' },
                    { label: 'CET-6 六级', value: 'cet6' },
                  ]"
                />
              </el-form-item>
              <el-form-item label="自定义卷名（留空自动生成）">
                <el-input v-model="autoForm.title" placeholder="例如：考前阅读听力冲刺卷 #1" />
              </el-form-item>
            </div>

            <el-form-item label="选择组卷模板">
              <div class="grid grid-cols-1 sm:grid-cols-2 gap-3 w-full">
                <div
                  v-for="tpl in [
                    { key: 'standard_cet', title: '标准四六级全卷', desc: '写作1 + 完整听力 + 三类阅读 + 翻译1（125分钟）' },
                    { key: 'reading_focus', title: '阅读冲刺特训卷', desc: '选词填空1 + 长篇阅读1 + 仔细阅读2（40分钟）' },
                    { key: 'listening_focus', title: '听力全套特训卷', desc: '完整 Section A / B / C 听力题组（30分钟）' },
                    { key: 'custom_quota', title: '自定义各题型配额', desc: '自由设定每类题型抽取题组数量' },
                  ]"
                  :key="tpl.key"
                  class="rounded-xl border p-4 cursor-pointer transition"
                  :class="
                    autoForm.template === tpl.key
                      ? 'border-indigo-500 bg-indigo-50/50'
                      : 'border-slate-200 hover:border-slate-300'
                  "
                  @click="autoForm.template = tpl.key as any"
                >
                  <div class="font-semibold text-slate-900 text-sm">{{ tpl.title }}</div>
                  <div class="text-xs text-slate-500 mt-1">{{ tpl.desc }}</div>
                </div>
              </div>
            </el-form-item>

            <!-- Custom Quota Matrix -->
            <div
              v-if="autoForm.template === 'custom_quota'"
              class="grid grid-cols-2 sm:grid-cols-4 gap-3 bg-slate-50 rounded-xl p-4 mb-4"
            >
              <div>
                <div class="text-xs text-slate-600 mb-1">写作</div>
                <el-input-number v-model="autoForm.quota.writing" :min="0" :max="3" size="small" />
              </div>
              <div>
                <div class="text-xs text-slate-600 mb-1">听力 Sec A</div>
                <el-input-number v-model="autoForm.quota.listening_a" :min="0" :max="5" size="small" />
              </div>
              <div>
                <div class="text-xs text-slate-600 mb-1">听力 Sec B</div>
                <el-input-number v-model="autoForm.quota.listening_b" :min="0" :max="5" size="small" />
              </div>
              <div>
                <div class="text-xs text-slate-600 mb-1">听力 Sec C</div>
                <el-input-number v-model="autoForm.quota.listening_c" :min="0" :max="5" size="small" />
              </div>
              <div>
                <div class="text-xs text-slate-600 mb-1">选词填空</div>
                <el-input-number v-model="autoForm.quota.banked_cloze" :min="0" :max="4" size="small" />
              </div>
              <div>
                <div class="text-xs text-slate-600 mb-1">长篇阅读</div>
                <el-input-number v-model="autoForm.quota.long_reading" :min="0" :max="4" size="small" />
              </div>
              <div>
                <div class="text-xs text-slate-600 mb-1">仔细阅读</div>
                <el-input-number v-model="autoForm.quota.careful_reading" :min="0" :max="6" size="small" />
              </div>
              <div>
                <div class="text-xs text-slate-600 mb-1">翻译</div>
                <el-input-number v-model="autoForm.quota.translation" :min="0" :max="3" size="small" />
              </div>
            </div>

            <div class="grid grid-cols-1 sm:grid-cols-3 gap-4 items-end">
              <el-form-item label="抽题年份范围">
                <div class="flex items-center gap-2">
                  <el-select v-model="autoForm.year_from" clearable placeholder="起">
                    <el-option v-for="y in yearOptions" :key="y" :label="y" :value="y" />
                  </el-select>
                  <span>-</span>
                  <el-select v-model="autoForm.year_to" clearable placeholder="止">
                    <el-option v-for="y in yearOptions" :key="y" :label="y" :value="y" />
                  </el-select>
                </div>
              </el-form-item>

              <el-form-item label="限时（分钟，可选）">
                <el-input-number
                  v-model="autoForm.time_limit_min"
                  :min="5"
                  :max="240"
                  class="w-full"
                />
              </el-form-item>

              <el-form-item label="抽题过滤">
                <el-checkbox v-model="autoForm.exclude_done">优先排除已做过的题组</el-checkbox>
              </el-form-item>
            </div>
          </el-form>

          <div class="flex items-center gap-3 pt-2">
            <el-button
              type="primary"
              size="large"
              :loading="generating"
              @click="handleAutoGenerate(true)"
            >
              <el-icon class="mr-1"><MagicStick /></el-icon>
              立即生成并开始练习
            </el-button>
            <el-button size="large" :loading="generating" @click="handleAutoGenerate(false)">
              仅保存至我的组卷
            </el-button>
          </div>
        </div>
      </el-tab-pane>

      <!-- Tab 2: Manual Basket -->
      <el-tab-pane :label="`手动选题篮 (${builder.selectedGroups.length})`" name="manual">
        <div class="space-y-5 pt-2">
          <div class="flex flex-wrap items-center justify-between gap-4 bg-slate-50 rounded-xl p-4">
            <div class="flex flex-wrap items-center gap-3 flex-1">
              <el-input
                v-model="builder.title"
                placeholder="输入自定义试卷标题"
                class="w-72"
              />
              <el-select v-model="builder.examType" class="w-32">
                <el-option label="CET-4" value="cet4" />
                <el-option label="CET-6" value="cet6" />
              </el-select>
              <el-input-number
                v-model="builder.timeLimitMin"
                :min="5"
                :max="240"
                placeholder="分钟"
              />
              <span class="text-xs text-slate-500">分钟</span>
            </div>
            <div class="flex items-center gap-2">
              <el-button @click="router.push('/drill')">去题库挑选题组</el-button>
              <el-button
                v-if="builder.selectedGroups.length > 0"
                type="danger"
                plain
                @click="builder.clear()"
              >
                清空
              </el-button>
            </div>
          </div>

          <div v-if="builder.selectedGroups.length > 0" class="space-y-2.5">
            <div class="text-xs text-slate-500">
              已选 {{ builder.selectedGroups.length }} 个题组，共 {{ builder.totalQuestions }} 题（可调整卷内先后顺序）
            </div>
            <div
              v-for="(g, idx) in builder.selectedGroups"
              :key="g.id"
              class="flex items-center justify-between gap-3 border border-slate-200 rounded-xl px-4 py-3"
            >
              <div class="flex items-center gap-3 min-w-0">
                <span class="w-6 h-6 rounded-full bg-indigo-50 text-indigo-700 text-xs font-bold flex items-center justify-center">
                  {{ idx + 1 }}
                </span>
                <el-tag size="small" effect="plain">{{ GROUP_TYPE_LABELS[g.group_type] }}</el-tag>
                <span class="text-sm font-medium text-slate-800 truncate">
                  {{ g.title || g.intro || `题组 #${g.id}` }}
                </span>
                <span class="text-xs text-slate-400 shrink-0">
                  {{ g.source_year }}年{{ g.source_month }}月 · {{ g.question_count }}题
                </span>
              </div>
              <div class="flex items-center gap-1 shrink-0">
                <el-button circle size="small" :disabled="idx === 0" @click="builder.moveGroup(idx, -1)">
                  <el-icon><ArrowUp /></el-icon>
                </el-button>
                <el-button
                  circle
                  size="small"
                  :disabled="idx === builder.selectedGroups.length - 1"
                  @click="builder.moveGroup(idx, 1)"
                >
                  <el-icon><ArrowDown /></el-icon>
                </el-button>
                <el-button circle size="small" type="danger" plain @click="builder.removeGroup(g.id)">
                  <el-icon><Delete /></el-icon>
                </el-button>
              </div>
            </div>

            <div class="pt-3 flex items-center gap-3">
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
            </div>
          </div>

          <el-empty v-else description="选题篮还是空的，点击上方「去题库挑选题组」添加喜欢的题目吧" />
        </div>
      </el-tab-pane>

      <!-- Tab 3: My Custom Papers -->
      <el-tab-pane :label="`我的组卷 (${myPapers.length})`" name="mine">
        <div v-loading="loadingMine" class="pt-2">
          <div v-if="myPapers.length > 0" class="grid grid-cols-1 md:grid-cols-2 gap-4">
            <div
              v-for="p in myPapers"
              :key="p.id"
              class="border border-slate-200 rounded-xl p-4 flex flex-col justify-between"
            >
              <div>
                <div class="flex items-center justify-between">
                  <el-tag size="small" :type="p.exam_type === 'cet4' ? 'primary' : 'warning'">
                    {{ p.exam_type.toUpperCase() }} 自组卷
                  </el-tag>
                  <span class="text-xs text-slate-400">
                    {{ new Date(p.created_at).toLocaleDateString() }}
                  </span>
                </div>
                <div class="font-bold text-slate-900 mt-2">{{ p.title }}</div>
                <div class="text-xs text-slate-500 mt-1.5 flex gap-3">
                  <span>{{ p.group_count }} 个题组</span>
                  <span>{{ p.question_count }} 题</span>
                  <span v-if="p.time_limit_sec">限时 {{ Math.round(p.time_limit_sec / 60) }} 分钟</span>
                  <span v-if="p.best_scaled_score != null" class="text-emerald-600 font-medium">
                    最高 {{ p.best_scaled_score }} 分
                  </span>
                </div>
              </div>
              <div class="mt-4 pt-3 border-t border-slate-100 flex items-center gap-2">
                <el-button type="primary" size="small" @click="startCustomPaper(p, true)">
                  <el-icon class="mr-1"><VideoPlay /></el-icon>
                  开始练习
                </el-button>
                <el-button size="small" plain @click="startCustomPaper(p, false)">不限时练</el-button>
                <el-button
                  size="small"
                  type="danger"
                  text
                  class="ml-auto"
                  @click="deleteCustomPaper(p)"
                >
                  删除
                </el-button>
              </div>
            </div>
          </div>
          <el-empty v-else description="你还没有创建过自主组卷，试试「智能一键组卷」吧" />
        </div>
      </el-tab-pane>
    </el-tabs>
  </div>
</template>
