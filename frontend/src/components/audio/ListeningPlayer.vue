<script setup lang="ts">
import { computed, onBeforeUnmount, ref, watch } from 'vue'
import { Headset, RefreshRight, VideoPause, VideoPlay } from '@element-plus/icons-vue'

const props = defineProps<{
  src: string
  segmentStart?: number | null
  segmentEnd?: number | null
  lockSegment?: boolean
  strictMock?: boolean
  compact?: boolean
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

const loopA = ref<number | null>(null)
const loopB = ref<number | null>(null)
const tempStopAt = ref<number | null>(null)

const minSec = computed(() =>
  props.lockSegment && props.segmentStart != null ? props.segmentStart : 0,
)
const maxSec = computed(() => {
  if (props.lockSegment && props.segmentEnd != null && props.segmentEnd > minSec.value) {
    return props.segmentEnd
  }
  return duration.value || props.segmentEnd || 100
})

const sliderValue = computed({
  get: () =>
    Math.max(minSec.value, Math.min(currentTime.value, maxSec.value || currentTime.value)),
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

function formatTooltip(val: number) {
  return formatTime(Math.max(0, val - minSec.value))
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
  el.playbackRate = playbackRate.value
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
      if (
        el.currentTime < props.segmentStart ||
        (props.segmentEnd && el.currentTime >= props.segmentEnd - 0.2)
      ) {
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
    loopB.value = currentTime.value > loopA.value + 0.5 ? currentTime.value : loopA.value + 3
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

  if (loopA.value != null && loopB.value != null && el.currentTime >= loopB.value) {
    el.currentTime = loopA.value
    return
  }
  if (tempStopAt.value != null && el.currentTime >= tempStopAt.value) {
    el.pause()
    tempStopAt.value = null
    return
  }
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
  <el-card
    shadow="never"
    class="cet-audio-bar no-print"
    :body-style="{ padding: compact ? '8px 12px' : '12px 16px' }"
  >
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

    <div class="audio-row">
      <el-button
        type="primary"
        circle
        :size="compact ? 'small' : 'default'"
        :disabled="strictMock && hasPlayedOnce"
        @click="togglePlay"
      >
        <el-icon>
          <VideoPause v-if="isPlaying" />
          <VideoPlay v-else />
        </el-icon>
      </el-button>

      <div class="audio-track">
        <div class="audio-meta">
          <el-space :size="6">
            <el-icon color="var(--el-color-primary)"><Headset /></el-icon>
            <el-text size="small" tag="b">
              {{ formatTime(Math.max(0, currentTime - minSec)) }} /
              {{ formatTime(Math.max(0, maxSec - minSec)) }}
            </el-text>
          </el-space>
          <el-space :size="6">
            <el-tag v-if="lockSegment && segmentStart != null" size="small" type="info" effect="plain">
              片段 {{ formatTime(segmentStart) }}–{{ formatTime(segmentEnd || maxSec) }}
            </el-tag>
            <el-tag v-if="strictMock" size="small" type="warning" effect="light">
              模考单次播放
            </el-tag>
          </el-space>
        </div>

        <el-slider
          v-model="sliderValue"
          :min="minSec"
          :max="maxSec > minSec ? maxSec : minSec + 1"
          :step="0.1"
          :disabled="strictMock"
          :format-tooltip="formatTooltip"
          size="small"
          class="audio-slider"
        />
      </div>

      <el-space v-if="!strictMock" :size="6" class="audio-controls">
        <el-dropdown trigger="click" @command="setRate">
          <el-button size="small" plain>
            {{ playbackRate.toFixed(2).replace(/\.00$/, '') }}x
          </el-button>
          <template #dropdown>
            <el-dropdown-menu>
              <el-dropdown-item :command="0.75">0.75x 慢速精听</el-dropdown-item>
              <el-dropdown-item :command="1.0">1.0x 原速</el-dropdown-item>
              <el-dropdown-item :command="1.25">1.25x 倍速</el-dropdown-item>
              <el-dropdown-item :command="1.5">1.5x 极速</el-dropdown-item>
            </el-dropdown-menu>
          </template>
        </el-dropdown>

        <el-button
          size="small"
          :type="loopB != null ? 'success' : loopA != null ? 'warning' : 'default'"
          plain
          :icon="RefreshRight"
          @click="handleSetLoopPoint"
        >
          {{ loopA == null ? '设A点' : loopB == null ? '设B点' : 'AB复读' }}
        </el-button>

        <el-button v-if="loopA != null" size="small" text type="info" @click="clearLoop">
          清除
        </el-button>
      </el-space>
    </div>
  </el-card>
</template>

<style scoped>
.cet-audio-bar {
  background-color: var(--el-fill-color-lighter);
  border-color: var(--el-border-color-light);
  margin: 10px 0 14px;
  overflow: hidden;
}

.cet-audio-bar :deep(.el-card__body) {
  overflow: hidden;
}

.audio-row {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 12px;
  overflow: hidden;
}

.audio-track {
  flex: 1;
  min-width: 200px;
  overflow: hidden;
}

.audio-meta {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 8px;
  margin-bottom: 2px;
}

.audio-slider {
  height: 24px;
  padding: 0 8px;
  box-sizing: border-box;
  --el-slider-button-size: 12px;
  --el-slider-button-wrapper-size: 24px;
  --el-slider-button-wrapper-offset: -10px;
}

.audio-controls {
  flex-shrink: 0;
}
</style>
