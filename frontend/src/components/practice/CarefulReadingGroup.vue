<script setup lang="ts">
import { computed } from 'vue'
import { Flag } from '@element-plus/icons-vue'
import type { PracticeSessionItem } from '@/types'

const props = defineProps<{
  item: PracticeSessionItem
  answers: Record<number, string>
  flaggedIds?: Set<number>
  reviewMode?: boolean
}>()

const emit = defineEmits<{
  (e: 'answer', questionId: number, val: string): void
  (e: 'toggle-flag', questionId: number): void
}>()

const paragraphs = computed<string[]>(() => props.item.content?.paragraphs || [])
const passageLabel = computed<string>(
  () => props.item.content?.passage_label || props.item.sub_category || 'Passage',
)
</script>

<template>
  <div class="grid grid-cols-1 lg:grid-cols-12 gap-5">
    <!-- Left Split Pane: Passage -->
    <div
      class="lg:col-span-6 bg-white rounded-2xl border border-slate-200 p-6 lg:max-h-[calc(100vh-170px)] lg:overflow-y-auto reading-scroll space-y-4"
    >
      <div class="flex items-center justify-between">
        <el-tag type="primary" effect="dark">仔细阅读 · {{ passageLabel }}</el-tag>
        <span class="text-xs text-slate-400">
          {{ item.source_year }}年{{ item.source_month }}月
        </span>
      </div>
      <p v-if="item.intro" class="text-xs font-semibold text-indigo-700">{{ item.intro }}</p>

      <div class="space-y-4 exam-serif text-[16px] leading-8 text-slate-800">
        <p v-for="(p, idx) in paragraphs" :key="idx" class="indent-6">
          {{ p }}
        </p>
      </div>
    </div>

    <!-- Right Split Pane: Multiple Choice Questions -->
    <div
      class="lg:col-span-6 space-y-4 lg:max-h-[calc(100vh-170px)] lg:overflow-y-auto reading-scroll pr-1"
    >
      <div
        v-for="q in item.questions"
        :key="q.id"
        class="bg-white rounded-2xl border p-5 space-y-3"
        :class="
          reviewMode
            ? q.is_correct
              ? 'border-emerald-300 bg-emerald-50/20'
              : 'border-rose-300 bg-rose-50/20'
            : 'border-slate-200'
        "
      >
        <div class="flex items-start justify-between gap-2">
          <div class="text-sm font-semibold text-slate-900 exam-serif leading-relaxed">
            <span class="font-sans text-indigo-700 mr-1.5">
              {{ q.display_no ?? q.order_in_group }}.
            </span>
            {{ q.stem }}
          </div>
          <el-button
            v-if="!reviewMode"
            circle
            size="small"
            :type="flaggedIds?.has(q.id) ? 'warning' : 'default'"
            plain
            @click="emit('toggle-flag', q.id)"
          >
            <el-icon><Flag /></el-icon>
          </el-button>
        </div>

        <div class="space-y-2">
          <button
            v-for="opt in q.options || []"
            :key="opt.label"
            type="button"
            :disabled="reviewMode"
            class="w-full text-left px-3.5 py-2.5 rounded-xl border text-sm exam-serif transition flex items-start gap-2.5 cursor-pointer disabled:cursor-default"
            :class="[
              reviewMode && opt.label === q.correct_answer
                ? 'border-emerald-500 bg-emerald-50 text-emerald-900 font-semibold'
                : reviewMode && answers[q.id] === opt.label && opt.label !== q.correct_answer
                  ? 'border-rose-400 bg-rose-50 text-rose-800'
                  : answers[q.id] === opt.label
                    ? 'border-indigo-500 bg-indigo-50 text-indigo-900 font-medium'
                    : 'border-slate-200 hover:border-indigo-300 hover:bg-slate-50 text-slate-700',
            ]"
            @click="emit('answer', q.id, opt.label)"
          >
            <span class="font-sans font-bold shrink-0">{{ opt.label }}.</span>
            <span>{{ opt.text }}</span>
          </button>
        </div>

        <div v-if="reviewMode" class="pt-2 border-t border-slate-100 text-xs flex gap-4">
          <span>
            你的选择：<b :class="q.is_correct ? 'text-emerald-600' : 'text-rose-600'">{{ answers[q.id] || '未作答' }}</b>
          </span>
          <span>
            正确答案：<b class="text-emerald-700">{{ q.correct_answer }}</b>
          </span>
        </div>
      </div>
    </div>
  </div>
</template>
