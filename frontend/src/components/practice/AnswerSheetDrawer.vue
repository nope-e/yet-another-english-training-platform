<script setup lang="ts">
import { GROUP_TYPE_LABELS, type PracticeSessionItem } from '@/types'

defineProps<{
  visible: boolean
  items: PracticeSessionItem[]
  answers: Record<number, string>
  flaggedIds: Set<number>
  activeItemIndex: number
}>()

const emit = defineEmits<{
  (e: 'update:visible', val: boolean): void
  (e: 'jump', itemIndex: number): void
}>()
</script>

<template>
  <el-drawer
    :model-value="visible"
    title="全局答题卡"
    size="360px"
    @update:model-value="(v: boolean) => emit('update:visible', v)"
  >
    <div class="space-y-5">
      <div class="flex items-center gap-4 text-xs text-slate-500">
        <span class="flex items-center gap-1.5">
          <span class="w-3 h-3 rounded bg-indigo-600 inline-block" />已作答
        </span>
        <span class="flex items-center gap-1.5">
          <span class="w-3 h-3 rounded bg-slate-200 inline-block" />未作答
        </span>
        <span class="flex items-center gap-1.5">
          <span class="w-3 h-3 rounded bg-amber-400 inline-block" />存疑标记
        </span>
      </div>

      <div v-for="(item, idx) in items" :key="item.item_id" class="space-y-2">
        <div
          class="flex items-center justify-between text-xs font-semibold cursor-pointer px-2 py-1 rounded-lg transition"
          :class="activeItemIndex === idx ? 'bg-indigo-50 text-indigo-700' : 'text-slate-700 hover:bg-slate-50'"
          @click="
            () => {
              emit('jump', idx)
              emit('update:visible', false)
            }
          "
        >
          <span>
            {{ idx + 1 }}. {{ GROUP_TYPE_LABELS[item.group_type] }}
            <span v-if="item.sub_category" class="font-normal text-slate-400">
              ({{ item.sub_category }})
            </span>
          </span>
          <span class="text-slate-400">{{ item.questions.length }} 题</span>
        </div>

        <div class="flex flex-wrap gap-1.5 pl-1">
          <button
            v-for="q in item.questions"
            :key="q.id"
            type="button"
            class="w-9 h-8 rounded-lg text-xs font-semibold transition cursor-pointer border"
            :class="[
              flaggedIds.has(q.id)
                ? 'bg-amber-100 border-amber-400 text-amber-900'
                : answers[q.id]?.trim()
                  ? 'bg-indigo-600 border-indigo-600 text-white'
                  : 'bg-white border-slate-200 text-slate-600 hover:border-indigo-400',
            ]"
            @click="
              () => {
                emit('jump', idx)
                emit('update:visible', false)
              }
            "
          >
            {{ q.display_no ?? (item.group_type === 'writing' ? '写' : item.group_type === 'translation' ? '译' : q.order_in_group) }}
          </button>
        </div>
      </div>
    </div>
  </el-drawer>
</template>
