<script setup lang="ts">
import { computed, onBeforeUnmount, ref, watch } from 'vue'
import {
  ArrowDown,
  ArrowUp,
  Headset,
  RefreshRight,
  VideoPause,
  VideoPlay,
} from '@element-plus/icons-vue'
import type { PracticeSessionItem } from '@/types'
import { formatQuestionRange, getSectionMeta } from '@/utils/cetPaper'

const props = withDefaults(
  defineProps<{
    item: PracticeSessionItem | null
    mode?: 'full' | 'section'
    visible?: boolean
    strictMock?: boolean
    requestPlay?: {
      itemId: number
      start: number
      end?: number | null
      mode?: 'full' | 'section'
      nonce: number
    } | null
  }>(),
  {
    mode: 'full',
    visible: true,
    strictMock: false,
    requestPlay: null,
  },
)

const emit = defineEmits<{
  (e: 'timeupdate', payload: { itemId: number; sec: number }): void
  (e: 'return-full'): void
}>()

const audioRef = ref<HTMLAudioElement | null>(null)
const collapsed = ref(false)
const isPlaying = ref(false)
const currentTime = ref(0)
const duration = ref(0)
const playbackRate = ref(1.0)
const hasPlayedOnce = ref(false)
const loopA = ref<number | null>(null)
const loopB = ref<number | null>(null)
const tempStopAt = ref<number | null>(null)

const isFullMode = computed(() => props.mode === 'full')

const itemLabel = computed(() => {
  if (!props.item) return '听力音频'
  if (isFullMode.value) return 'Part II · 完整听力'
  const meta = getSectionMeta(props.item)
  const range = formatQuestionRange(props.item)
  return `${meta.sectionLabel || 'Part II'} · ${meta.subLabel} (${range})`
})

const minSec = computed(() => (isFullMode.value ? 0 : props.item?.audio_start_sec ?? 0))
const maxSec = computed(() => {
  if (isFullMode.value) {
    return duration.value || props.item?.audio_duration_sec || 100
  }
  if (
    props.item?.audio_end_sec != null &&
    props.item.audio_end_sec > minSec.value
  ) {
    return props.item.audio_end_sec
  }
  return duration.value || props.item?.audio_duration_sec || props.item?.audio_end_sec || 100
})

const sliderValue = computed({
  get: () =>
    Math.max(
      minSec.value,
      Math.min(currentTime.value, maxSec.value || currentTime.value),
    ),
  set: (val: number) => {
    const el = audioRef.value
    if (!el) return
    tempStopAt.value = null
    el.currentTime = Math.max(0, val)
    currentTime.value = el.currentTime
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

async function seekAndPlay(start: number, end?: number | null) {
  const el = audioRef.value
  if (!el) return
  collapsed.value = false
  tempStopAt.value = end ?? null
  el.currentTime = Math.max(0, start)
  currentTime.value = el.currentTime
  el.playbackRate = playbackRate.value
  await el.play()
}

async function togglePlay() {
  const el = audioRef.value
  if (!el || !props.item?.audio_url) return
  if (isPlaying.value) {
    if (props.strictMock) return
    el.pause()
  } else {
    if (props.strictMock && hasPlayedOnce.value) return
    if (!isFullMode.value && props.item.audio_start_sec != null) {
      if (
        el.currentTime < props.item.audio_start_sec ||
        (props.item.audio_end_sec && el.currentTime >= props.item.audio_end_sec - 0.2)
      ) {
        el.currentTime = props.item.audio_start_sec
      }
    }
    el.playbackRate = playbackRate.value
    await el.play()
  }
}

function handleReturnFull() {
  clearLoop()
  tempStopAt.value = null
  emit('return-full')
}

function setRate(rate: number) {
  playbackRate.value = rate
  if (audioRef.value) audioRef.value.playbackRate = rate
}

function handleSetLoopPoint() {
  if (loopA.value == null) {
    loopA.value = currentTime.value
  } else if (loopB.value == null) {
    loopB.value =
      currentTime.value > loopA.value + 0.5 ? currentTime.value : loopA.value + 3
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
  if (!isFullMode.value && props.item?.audio_start_sec != null) {
    el.currentTime = props.item.audio_start_sec
    currentTime.value = props.item.audio_start_sec
  }
}

function onTimeUpdate() {
  const el = audioRef.value
  if (!el || !props.item) return
  currentTime.value = el.currentTime
  emit('timeupdate', { itemId: props.item.item_id, sec: el.currentTime })

  if (loopA.value != null && loopB.value != null && el.currentTime >= loopB.value) {
    el.currentTime = loopA.value
    return
  }
  if (tempStopAt.value != null && el.currentTime >= tempStopAt.value) {
    el.pause()
    tempStopAt.value = null
    return
  }
  if (
    !isFullMode.value &&
    props.item.audio_end_sec != null &&
    el.currentTime >= props.item.audio_end_sec
  ) {
    el.pause()
    hasPlayedOnce.value = true
  }
}

watch(
  () => props.item?.item_id,
  () => {
    clearLoop()
    tempStopAt.value = null
    hasPlayedOnce.value = false
    const el = audioRef.value
    if (el) {
      el.pause()
      if (!isFullMode.value && props.item?.audio_start_sec != null) {
        el.currentTime = props.item.audio_start_sec
        currentTime.value = props.item.audio_start_sec
      }
    }
  },
)

watch(
  () => props.mode,
  (nextMode) => {
    if (nextMode === 'full') {
      clearLoop()
      tempStopAt.value = null
    }
  },
)

watch(
  () => props.requestPlay?.nonce,
  async () => {
    if (!props.requestPlay) return
    // Wait a tick in case item just switched and <audio> src updated
    setTimeout(() => {
      void seekAndPlay(props.requestPlay!.start, props.requestPlay!.end)
    }, 60)
  },
)

onBeforeUnmount(() => {
  audioRef.value?.pause()
})
</script>

<template>
  <div v-if="item && item.audio_url" class="floating-audio-host no-print">
    <audio
      ref="audioRef"
      :src="item.audio_url"
      preload="metadata"
      @loadedmetadata="onLoadedMetadata"
      @timeupdate="onTimeUpdate"
      @play="isPlaying = true"
      @pause="isPlaying = false"
      @ended="
        () => {
          isPlaying = false
          hasPlayedOnce = true
        }
      "
    />

    <Transition name="floating-audio-fade">
      <div v-show="visible" class="floating-audio-wrap">
        <!-- Collapsed Compact Pill -->
        <el-button
          v-if="collapsed"
          type="primary"
          round
          class="collapsed-pill"
          :icon="Headset"
          @click="collapsed = false"
        >
          {{ isPlaying ? '听力播放中' : '听力音频' }}
          <el-icon style="margin-left: 6px"><ArrowUp /></el-icon>
        </el-button>

        <!-- Expanded Floating Capsule -->
        <el-card
          v-else
          shadow="always"
          class="audio-capsule"
          body-style="padding: 8px 14px"
        >
          <div class="capsule-row">
            <el-button
              type="primary"
              circle
              size="small"
              :disabled="strictMock && hasPlayedOnce"
              @click="togglePlay"
            >
              <el-icon>
                <VideoPause v-if="isPlaying" />
                <VideoPlay v-else />
              </el-icon>
            </el-button>

            <div class="capsule-center">
              <div class="capsule-meta">
                <el-space :size="6">
                  <el-icon color="var(--el-color-primary)"><Headset /></el-icon>
                  <el-text size="small" tag="b" truncated style="max-width: 190px">
                    {{ itemLabel }}
                  </el-text>
                </el-space>
                <el-text size="small" type="info" style="font-variant-numeric: tabular-nums">
                  {{ formatTime(Math.max(0, currentTime - minSec)) }} /
                  {{ formatTime(Math.max(0, maxSec - minSec)) }}
                </el-text>
              </div>
              <el-slider
                v-model="sliderValue"
                :min="minSec"
                :max="maxSec > minSec ? maxSec : minSec + 1"
                :step="0.1"
                :disabled="strictMock"
                :format-tooltip="formatTooltip"
                size="small"
                class="capsule-slider"
              />
            </div>

            <el-space v-if="!strictMock" :size="4" class="capsule-controls">
              <el-tooltip v-if="!isFullMode" content="返回完整听力音频" placement="top">
                <el-button size="small" type="primary" plain @click="handleReturnFull">
                  完整音频
                </el-button>
              </el-tooltip>

              <el-dropdown trigger="click" @command="setRate">
                <el-button size="small" text bg>
                  {{ playbackRate.toFixed(2).replace(/\.00$/, '') }}x
                </el-button>
                <template #dropdown>
                  <el-dropdown-menu>
                    <el-dropdown-item :command="0.75">0.75x 慢速</el-dropdown-item>
                    <el-dropdown-item :command="1.0">1.0x 原速</el-dropdown-item>
                    <el-dropdown-item :command="1.25">1.25x 倍速</el-dropdown-item>
                    <el-dropdown-item :command="1.5">1.5x 极速</el-dropdown-item>
                  </el-dropdown-menu>
                </template>
              </el-dropdown>

              <el-tooltip content="AB 复读" placement="top">
                <el-button
                  size="small"
                  text
                  bg
                  :type="loopB != null ? 'success' : loopA != null ? 'warning' : 'default'"
                  :icon="RefreshRight"
                  @click="handleSetLoopPoint"
                >
                  {{ loopA == null ? 'AB' : loopB == null ? '设B' : '复读' }}
                </el-button>
              </el-tooltip>

              <el-button v-if="loopA != null" size="small" text type="info" @click="clearLoop">
                清
              </el-button>
            </el-space>

            <el-tooltip v-else-if="!isFullMode" content="返回完整听力音频" placement="top">
              <el-button size="small" type="primary" plain @click="handleReturnFull">
                完整音频
              </el-button>
            </el-tooltip>

            <el-tooltip content="收起播放器" placement="top">
              <el-button circle size="small" text :icon="ArrowDown" @click="collapsed = true" />
            </el-tooltip>
          </div>
        </el-card>
      </div>
    </Transition>
  </div>
</template>

<style scoped>
.floating-audio-wrap {
  position: fixed;
  bottom: 18px;
  left: 50%;
  transform: translateX(-50%);
  z-index: 40;
  max-width: min(720px, calc(100vw - 24px));
  width: auto;
  overflow: visible;
}

.floating-audio-fade-enter-active,
.floating-audio-fade-leave-active {
  transition: opacity 0.2s ease, transform 0.2s ease;
}

.floating-audio-fade-enter-from,
.floating-audio-fade-leave-to {
  opacity: 0;
  transform: translateX(-50%) translateY(14px);
}

.collapsed-pill {
  box-shadow: 0 6px 20px rgba(0, 0, 0, 0.16);
}

.audio-capsule {
  width: min(680px, calc(100vw - 24px));
  border-radius: 999px;
  border: 1px solid var(--el-border-color-light);
  box-shadow: 0 8px 28px rgba(0, 0, 0, 0.14);
  overflow: hidden;
}

.audio-capsule :deep(.el-card__body) {
  overflow: hidden;
}

.capsule-row {
  display: flex;
  align-items: center;
  gap: 10px;
  overflow: hidden;
}

.capsule-center {
  flex: 1;
  min-width: 140px;
  overflow: hidden;
}

.capsule-meta {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 8px;
}

.capsule-slider {
  height: 22px;
  padding: 0 8px;
  box-sizing: border-box;
  --el-slider-button-size: 12px;
  --el-slider-button-wrapper-size: 24px;
  --el-slider-button-wrapper-offset: -10px;
}

.capsule-controls {
  flex-shrink: 0;
}
</style>
