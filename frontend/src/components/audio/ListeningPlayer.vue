<script setup lang="ts">
import { computed, onBeforeUnmount, ref, watch } from 'vue'
import { VideoPause, VideoPlay, RefreshRight } from '@element-plus/icons-vue'

const props = defineProps<{
  src: string
  segmentStart?: number | null
  segmentEnd?: number | null
  lockSegment?: boolean
  strictMock?: boolean
}>()

const emit = defineEmits<{
  (e: 'timeupdate', sec: number): void
}>()

const audioRef = ref<HTMLAudioElement | null>(null)
const isPlaying = ref(false)
const currentTime = ref(0)
const duration = ref(0)
const playbackRate = ref(1.0)
const hasPlayedOnce = ref(false)

// AB Loop repeat state
const loopA = ref<number | null>(null)
const loopB = ref<number | null>(null)
// Optional temporary end target when clicking a single paragraph/question
const tempStopAt = ref<number | null>(null)

const minSec = computed(() => (props.lockSegment && props.segmentStart != null ? props.segmentStart : 0))
const maxSec = computed(() => {
  if (props.lockSegment && props.segmentEnd != null && props.segmentEnd > minSec.value) {
    return props.segmentEnd
  }
  return duration.value || props.segmentEnd || 0
})

const sliderValue = computed({
  get: () => Math.max(minSec.value, Math.min(currentTime.value, maxSec.value || currentTime.value)),
  set: (val: number) => {
    seekTo(val)
  },
})

function formatTime(sec: number) {
  if (!Number.isFinite(sec) || sec < 0) return '00:00'
  const m = Math.floor(sec / 60)
  const s = Math.floor(sec % 60)
  return `${String(m).padStart(2, '0')}:${String(s).padStart(2, '0')}`
}

function seekTo(sec: number, stopAt?: number | null) {
  const el = audioRef.value
  if (!el) return
  tempStopAt.value = stopAt ?? null
  el.currentTime = Math.max(0, sec)
  currentTime.value = el.currentTime
}

async function seekAndPlay(start: number, end?: number | null) {
  const el = audioRef.value
  if (!el) return
  tempStopAt.value = end ?? null
  el.currentTime = Math.max(0, start)
  currentTime.value = el.currentTime
  await el.play()
}

async function togglePlay() {
  const el = audioRef.value
  if (!el) return
  if (isPlaying.value) {
    if (props.strictMock) return
    el.pause()
  } else {
    if (props.strictMock && hasPlayedOnce.value) return
    if (props.lockSegment && props.segmentStart != null) {
      if (el.currentTime < props.segmentStart || (props.segmentEnd && el.currentTime >= props.segmentEnd - 0.2)) {
        el.currentTime = props.segmentStart
      }
    }
    el.playbackRate = playbackRate.value
    await el.play()
  }
}

function setRate(rate: number) {
  playbackRate.value = rate
  if (audioRef.value) {
    audioRef.value.playbackRate = rate
  }
}

function handleSetLoopPoint() {
  if (loopA.value == null) {
    loopA.value = currentTime.value
  } else if (loopB.value == null) {
    if (currentTime.value > loopA.value + 0.5) {
      loopB.value = currentTime.value
    } else {
      loopB.value = loopA.value + 3
    }
  } else {
    loopA.value = null
    loopB.value = null
  }
}

function clearLoop() {
  loopA.value = null
  loopB.value = null
}

function onLoadedMetadata() {
  const el = audioRef.value
  if (!el) return
  duration.value = el.duration || 0
  if (props.lockSegment && props.segmentStart != null) {
    el.currentTime = props.segmentStart
    currentTime.value = props.segmentStart
  }
}

function onTimeUpdate() {
  const el = audioRef.value
  if (!el) return
  currentTime.value = el.currentTime
  emit('timeupdate', el.currentTime)

  // AB loop check
  if (loopA.value != null && loopB.value != null && el.currentTime >= loopB.value) {
    el.currentTime = loopA.value
    return
  }
  // Single-sentence/question click stop check
  if (tempStopAt.value != null && el.currentTime >= tempStopAt.value) {
    el.pause()
    tempStopAt.value = null
    return
  }
  // Segment boundary check
  if (props.lockSegment && props.segmentEnd != null && el.currentTime >= props.segmentEnd) {
    el.pause()
    hasPlayedOnce.value = true
  }
}

function onPlay() {
  isPlaying.value = true
}

function onPause() {
  isPlaying.value = false
}

function onEnded() {
  isPlaying.value = false
  hasPlayedOnce.value = true
}

watch(
  () => [props.src, props.segmentStart, props.segmentEnd],
  () => {
    clearLoop()
    tempStopAt.value = null
    hasPlayedOnce.value = false
    const el = audioRef.value
    if (el) {
      el.pause()
      if (props.lockSegment && props.segmentStart != null) {
        el.currentTime = props.segmentStart
        currentTime.value = props.segmentStart
      }
    }
  },
)

onBeforeUnmount(() => {
  audioRef.value?.pause()
})

defineExpose({
  seekTo,
  seekAndPlay,
})
</script>

<template>
  <div class="bg-slate-900 text-white rounded-2xl p-4 shadow-sm space-y-3">
    <audio
      ref="audioRef"
      :src="src"
      preload="metadata"
      @loadedmetadata="onLoadedMetadata"
      @timeupdate="onTimeUpdate"
      @play="onPlay"
      @pause="onPause"
      @ended="onEnded"
    />

    <div class="flex flex-wrap items-center gap-3">
      <button
        type="button"
        class="w-10 h-10 rounded-full bg-indigo-500 hover:bg-indigo-400 disabled:bg-slate-700 flex items-center justify-center transition cursor-pointer shrink-0"
        :disabled="strictMock && hasPlayedOnce"
        @click="togglePlay"
      >
        <el-icon :size="20">
          <VideoPause v-if="isPlaying" />
          <VideoPlay v-else />
        </el-icon>
      </button>

      <div class="flex-1 min-w-44">
        <div class="flex items-center justify-between text-xs text-slate-300 mb-1">
          <span>
            {{ formatTime(Math.max(0, currentTime - minSec)) }} /
            {{ formatTime(Math.max(0, maxSec - minSec)) }}
          </span>
          <span v-if="lockSegment && segmentStart != null" class="text-indigo-300">
            本题组片段 {{ formatTime(segmentStart) }} - {{ formatTime(segmentEnd || maxSec) }}
          </span>
          <span v-if="strictMock" class="text-amber-300">模考单次播放</span>
        </div>

        <input
          v-model.number="sliderValue"
          type="range"
          :min="minSec"
          :max="maxSec || 100"
          step="0.1"
          :disabled="strictMock"
          class="w-full accent-indigo-400 cursor-pointer disabled:opacity-50"
        />
      </div>

      <!-- Precision controls (disabled in strict mock) -->
      <div v-if="!strictMock" class="flex items-center gap-2 shrink-0">
        <el-dropdown trigger="click" @command="setRate">
          <button
            type="button"
            class="px-2.5 py-1 rounded-lg bg-slate-800 hover:bg-slate-700 text-xs font-mono text-slate-200 cursor-pointer"
          >
            {{ playbackRate.toFixed(2).replace(/\.00$/, '') }}x
          </button>
          <template #dropdown>
            <el-dropdown-menu>
              <el-dropdown-item :command="0.75">0.75x 慢速精听</el-dropdown-item>
              <el-dropdown-item :command="1.0">1.0x 原速</el-dropdown-item>
              <el-dropdown-item :command="1.25">1.25x 倍速</el-dropdown-item>
              <el-dropdown-item :command="1.5">1.5x 极速</el-dropdown-item>
            </el-dropdown-menu>
          </template>
        </el-dropdown>

        <button
          type="button"
          class="px-2.5 py-1 rounded-lg text-xs flex items-center gap-1 transition cursor-pointer"
          :class="
            loopB != null
              ? 'bg-emerald-600 text-white'
              : loopA != null
                ? 'bg-amber-600 text-white'
                : 'bg-slate-800 hover:bg-slate-700 text-slate-200'
          "
          @click="handleSetLoopPoint"
        >
          <el-icon><RefreshRight /></el-icon>
          <span v-if="loopA == null">设A点</span>
          <span v-else-if="loopB == null">设B点</span>
          <span v-else>AB复读中</span>
        </button>

        <button
          v-if="loopA != null"
          type="button"
          class="text-xs text-slate-400 hover:text-white cursor-pointer"
          @click="clearLoop"
        >
          清除
        </button>
      </div>
    </div>
  </div>
</template>
