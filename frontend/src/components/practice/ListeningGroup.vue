<script setup lang="ts">
import { computed, ref } from 'vue'
import { Headset, Flag } from '@element-plus/icons-vue'
import ListeningPlayer from '@/components/audio/ListeningPlayer.vue'
import type { PracticeSessionItem, TimeRange } from '@/types'

const props = defineProps<{
  item: PracticeSessionItem
  answers: Record<number, string>
  flaggedIds?: Set<number>
  reviewMode?: boolean
  strictMock?: boolean
}>()

const emit = defineEmits<{
  (e: 'answer', questionId: number, val: string): void
  (e: 'toggle-flag', questionId: number): void
}>()

const playerRef = ref<InstanceType<typeof ListeningPlayer> | null>(null)
const currentAudioSec = ref(0)
const showTranscript = ref(Boolean(props.reviewMode))

const transcriptList = computed<string[]>(() => props.item.content?.transcript || [])
const paragraphRanges = computed<TimeRange[]>(
  () => props.item.content?.audio_timing?.paragraph_ranges || [],
)

const activeParaIdx = computed(() => {
  const sec = currentAudioSec.value
  return paragraphRanges.value.findIndex((r) => sec >= r.start && sec <= r.end + 0.25)
})

function playParagraph(idx: number) {
  const range = paragraphRanges.value[idx]
  if (range && playerRef.value) {
    playerRef.value.seekAndPlay(range.start, range.end)
  }
}

function playQuestionAudio(start: number | null, end: number | null) {
  if (start != null && playerRef.value) {
    playerRef.value.seekAndPlay(start, end)
  }
}
</script>

<template>
  <div class="space-y-5">
    <!-- Header & Directions -->
    <div class="bg-white rounded-2xl border border-slate-200 p-5 space-y-2">
      <div class="flex flex-wrap items-center justify-between gap-2">
        <div class="flex items-center gap-2">
          <el-tag type="primary" effect="dark">听力 {{ item.sub_category || '' }}</el-tag>
          <span class="text-xs text-slate-400">
            {{ item.source_year }}年{{ item.source_month }}月
          </span>
        </div>
        <el-button
          v-if="reviewMode && transcriptList.length > 0"
          size="small"
          plain
          @click="showTranscript = !showTranscript"
        >
          {{ showTranscript ? '隐藏听力原文' : '显示听力原文（支持点击精听）' }}
        </el-button>
      </div>
      <p v-if="item.directions" class="text-xs text-slate-500 leading-relaxed">
        {{ item.directions }}
      </p>
      <p v-if="item.intro" class="text-sm font-semibold text-indigo-700 exam-serif">
        {{ item.intro }}
      </p>
    </div>

    <!-- Audio Player -->
    <ListeningPlayer
      v-if="item.audio_url"
      ref="playerRef"
      :src="item.audio_url"
      :segment-start="item.audio_start_sec"
      :segment-end="item.audio_end_sec"
      :lock-segment="true"
      :strict-mock="strictMock && !reviewMode"
      @timeupdate="(s) => (currentAudioSec = s)"
    />

    <!-- Interactive Transcript (Review Mode) -->
    <div
      v-if="reviewMode && showTranscript && transcriptList.length > 0"
      class="bg-indigo-50/40 border border-indigo-200 rounded-2xl p-5 space-y-2.5"
    >
      <div class="text-xs font-semibold text-indigo-700 flex items-center gap-1.5">
        <el-icon><Headset /></el-icon>
        听力精听原文（点击任意段落即可精确跳转播放）
      </div>
      <p
        v-for="(para, idx) in transcriptList"
        :key="idx"
        class="text-sm leading-relaxed exam-serif px-3 py-2 rounded-lg cursor-pointer transition"
        :class="
          activeParaIdx === idx
            ? 'bg-indigo-600 text-white shadow-sm'
            : 'text-slate-700 hover:bg-indigo-100/70'
        "
        @click="playParagraph(idx)"
      >
        {{ para }}
      </p>
    </div>

    <!-- Questions -->
    <div class="space-y-4">
      <div
        v-for="q in item.questions"
        :key="q.id"
        class="bg-white rounded-2xl border p-5 transition"
        :class="
          reviewMode
            ? q.is_correct
              ? 'border-emerald-300 bg-emerald-50/20'
              : 'border-rose-300 bg-rose-50/20'
            : 'border-slate-200'
        "
      >
        <div class="flex items-start justify-between gap-3 mb-3">
          <div class="flex items-start gap-2.5">
            <span
              class="px-2.5 py-0.5 rounded-lg bg-slate-100 text-slate-800 text-xs font-bold shrink-0 mt-0.5"
            >
              Q{{ q.display_no ?? q.order_in_group }}
            </span>
            <div class="text-sm font-medium text-slate-900 exam-serif leading-relaxed">
              <!-- In real CET exam, listening stems are spoken; show stem in review mode or as helper -->
              <span v-if="reviewMode">{{ q.stem }}</span>
              <span v-else class="text-slate-500 text-xs">
                请听录音并从以下四个选项中选择最佳答案
              </span>
            </div>
          </div>

          <div class="flex items-center gap-1.5 shrink-0">
            <el-tooltip
              v-if="reviewMode && q.audio_start_sec != null"
              content="播放本题读题录音"
              placement="top"
            >
              <el-button
                circle
                size="small"
                type="primary"
                plain
                @click="playQuestionAudio(q.audio_start_sec, q.audio_end_sec)"
              >
                <el-icon><Headset /></el-icon>
              </el-button>
            </el-tooltip>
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
        </div>

        <div class="grid grid-cols-1 gap-2">
          <button
            v-for="opt in q.options || []"
            :key="opt.label"
            type="button"
            :disabled="reviewMode"
            class="text-left px-4 py-2.5 rounded-xl border text-sm exam-serif transition flex items-start gap-2.5 cursor-pointer disabled:cursor-default"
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

        <div v-if="reviewMode" class="mt-3 pt-3 border-t border-slate-100 flex items-center gap-4 text-xs">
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
