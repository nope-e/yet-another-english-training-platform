<script setup lang="ts">
import { computed, ref } from 'vue'
import type { PracticeSessionItem } from '@/types'

const props = defineProps<{
  item: PracticeSessionItem
  answers: Record<number, string>
  reviewMode?: boolean
}>()

const emit = defineEmits<{
  (e: 'answer', questionId: number, val: string): void
}>()

interface LabeledParagraph {
  label: string
  text: string
}

const paragraphs = computed<LabeledParagraph[]>(() => props.item.content?.paragraphs || [])
const paragraphLabels = computed(() => paragraphs.value.map((p) => p.label))
const highlightedLabel = ref<string | null>(null)

function jumpToParagraph(label: string) {
  highlightedLabel.value = label
  const el = document.getElementById(`lr-para-${props.item.group_id}-${label}`)
  el?.scrollIntoView({ behavior: 'smooth', block: 'center' })
}
</script>

<template>
  <div class="grid grid-cols-1 lg:grid-cols-12 gap-5">
    <!-- Left Split Pane: Long Article Paragraphs A-N -->
    <div
      class="lg:col-span-7 bg-white rounded-2xl border border-slate-200 p-6 lg:max-h-[calc(100vh-170px)] lg:overflow-y-auto reading-scroll space-y-4"
    >
      <div class="flex items-center justify-between gap-2">
        <el-tag type="primary" effect="dark">长篇阅读 · 信息匹配 (Section B)</el-tag>
        <div class="flex flex-wrap gap-1">
          <button
            v-for="lbl in paragraphLabels"
            :key="lbl"
            type="button"
            class="w-6 h-6 rounded text-xs font-bold transition cursor-pointer"
            :class="
              highlightedLabel === lbl
                ? 'bg-indigo-600 text-white'
                : 'bg-slate-100 hover:bg-indigo-100 text-slate-600'
            "
            @click="jumpToParagraph(lbl)"
          >
            {{ lbl }}
          </button>
        </div>
      </div>

      <h2 v-if="item.title" class="text-xl font-bold text-slate-900 exam-serif leading-snug">
        {{ item.title }}
      </h2>
      <p v-if="item.directions" class="text-xs text-slate-500 leading-relaxed">
        {{ item.directions }}
      </p>

      <div class="space-y-4 pt-2">
        <div
          v-for="p in paragraphs"
          :id="`lr-para-${item.group_id}-${p.label}`"
          :key="p.label"
          class="p-3.5 rounded-xl transition exam-serif text-[15px] leading-7"
          :class="
            highlightedLabel === p.label
              ? 'bg-amber-50 ring-2 ring-amber-300 text-slate-900'
              : 'hover:bg-slate-50 text-slate-800'
          "
        >
          <span
            class="inline-block font-sans font-bold text-xs px-2 py-0.5 rounded bg-indigo-100 text-indigo-800 mr-2"
          >
            [{{ p.label }}]
          </span>
          <span>{{ p.text }}</span>
        </div>
      </div>
    </div>

    <!-- Right Split Pane: 10 Matching Statements -->
    <div
      class="lg:col-span-5 space-y-3 lg:max-h-[calc(100vh-170px)] lg:overflow-y-auto reading-scroll pr-1"
    >
      <div
        v-for="q in item.questions"
        :key="q.id"
        class="bg-white rounded-xl border p-4 space-y-2.5"
        :class="
          reviewMode
            ? q.is_correct
              ? 'border-emerald-300 bg-emerald-50/20'
              : 'border-rose-300 bg-rose-50/20'
            : 'border-slate-200'
        "
      >
        <div class="flex items-start justify-between gap-3">
          <div class="text-sm text-slate-800 exam-serif leading-relaxed">
            <span class="font-sans font-bold text-indigo-700 mr-1.5">
              {{ q.display_no ?? q.order_in_group }}.
            </span>
            {{ q.stem }}
          </div>
          <el-select
            :model-value="answers[q.id] || ''"
            :disabled="reviewMode"
            placeholder="段号"
            size="small"
            class="w-24 shrink-0"
            @change="(val: string) => emit('answer', q.id, val)"
          >
            <el-option v-for="lbl in paragraphLabels" :key="lbl" :label="lbl" :value="lbl" />
          </el-select>
        </div>

        <div v-if="reviewMode" class="flex items-center justify-between text-xs pt-2 border-t border-slate-100">
          <div class="space-x-3">
            <span>
              你的答案：<b :class="q.is_correct ? 'text-emerald-600' : 'text-rose-600'">{{ answers[q.id] || '未填' }}</b>
            </span>
            <span>
              正确段落：<b class="text-emerald-700">{{ q.correct_answer }}</b>
            </span>
          </div>
          <el-button
            v-if="q.correct_answer"
            size="small"
            type="primary"
            link
            @click="jumpToParagraph(q.correct_answer!)"
          >
            定位至 [{{ q.correct_answer }}] 段
          </el-button>
        </div>
      </div>
    </div>
  </div>
</template>
