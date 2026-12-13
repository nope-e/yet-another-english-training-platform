<script setup lang="ts">
import { computed, ref } from 'vue'
import { Flag, Headset, Hide, Star, StarFilled, VideoPlay, View } from '@element-plus/icons-vue'
import type { OptionItem, PracticeQuestion, PracticeSessionItem, TimeRange } from '@/types'

const props = defineProps<{
  item: PracticeSessionItem
  mode: 'browse' | 'practice' | 'review'
  answers?: Record<number, string>
  flaggedIds?: Set<number>
  strictMock?: boolean
  showStems?: boolean
  showAnswers?: boolean
  showAnswersInPrint?: boolean
  activeAudioSec?: number
  isAudioActive?: boolean
  focusedQuestionId?: number | null
}>()

const emit = defineEmits<{
  (e: 'answer', questionId: number, val: string): void
  (e: 'toggle-flag', questionId: number): void
  (e: 'toggle-bookmark', question: PracticeQuestion): void
  (e: 'toggle-wrong-book', question: PracticeQuestion): void
  (e: 'attempt-answer'): void
  (e: 'play-audio', payload: { item: PracticeSessionItem; start: number; end?: number | null }): void
  (e: 'focus-question', questionId: number): void
}>()

const transcriptOpen = ref<string[]>([])
const groupShowStems = ref(false)
const revealedStemIds = ref<Set<number>>(new Set())

function isQuestionStemVisible(qId: number): boolean {
  return Boolean(
    props.mode === 'review' ||
      props.showStems ||
      groupShowStems.value ||
      revealedStemIds.value.has(qId),
  )
}

function toggleGroupStems() {
  groupShowStems.value = !groupShowStems.value
}

function toggleQuestionStem(qId: number) {
  const next = new Set(revealedStemIds.value)
  if (next.has(qId)) {
    next.delete(qId)
  } else {
    next.add(qId)
  }
  revealedStemIds.value = next
}

const transcriptList = computed<string[]>(() => props.item.content?.transcript || [])
const paragraphRanges = computed<TimeRange[]>(
  () => props.item.content?.audio_timing?.paragraph_ranges || [],
)

const activeParaIdx = computed(() => {
  if (!props.isAudioActive || props.activeAudioSec == null) return -1
  const sec = props.activeAudioSec
  return paragraphRanges.value.findIndex((r) => sec >= r.start && sec <= r.end + 0.25)
})

function isTwoColumn(options: OptionItem[] | null): boolean {
  if (!options || options.length !== 4) return false
  return options.every((o) => o.text.length <= 36)
}

function playGroupAudio() {
  if (!props.item.audio_url) return
  emit('play-audio', {
    item: props.item,
    start: props.item.audio_start_sec ?? 0,
    end: props.item.audio_end_sec ?? null,
  })
}

function playParagraph(idx: number) {
  const range = paragraphRanges.value[idx]
  if (range) {
    emit('play-audio', { item: props.item, start: range.start, end: range.end })
  }
}

function playQuestionAudio(start: number | null, end: number | null) {
  if (start != null) {
    emit('play-audio', { item: props.item, start, end })
  }
}

function handleQuestionFocus(qId: number) {
  if (props.mode === 'practice') {
    emit('focus-question', qId)
  }
}

function handleOptionClick(qId: number, label: string) {
  if (props.mode === 'browse') {
    emit('attempt-answer')
    return
  }
  if (props.mode === 'practice') {
    emit('focus-question', qId)
    const current = props.answers?.[qId]
    emit('answer', qId, current === label ? '' : label)
  }
}
</script>

<template>
  <div class="cet-listening-group">
    <!-- Authentic CET italicized intro + prominent group audio & stem buttons -->
    <div class="cet-group-intro-row">
      <div v-if="item.intro" class="cet-group-intro">
        {{ item.intro }}
      </div>
      <el-space :size="8" class="no-print">
        <el-button
          v-if="mode === 'browse'"
          size="default"
          :type="showStems || groupShowStems ? 'primary' : 'default'"
          plain
          :icon="showStems || groupShowStems ? Hide : View"
          :disabled="Boolean(showStems)"
          @click="toggleGroupStems"
        >
          {{ showStems || groupShowStems ? '隐藏题干' : '显示题干' }}
        </el-button>
        <el-button
          v-if="item.audio_url"
          size="default"
          type="primary"
          :icon="VideoPlay"
          @click="playGroupAudio"
        >
          播放听力
        </el-button>
      </el-space>
    </div>

    <!-- Review / Browse-with-Answers Interactive Transcript -->
    <el-collapse
      v-if="(mode === 'review' || (mode === 'browse' && showAnswers)) && transcriptList.length > 0"
      v-model="transcriptOpen"
      class="cet-transcript-collapse no-print"
    >
      <el-collapse-item name="transcript">
        <template #title>
          <el-space :size="6">
            <el-icon color="var(--el-color-primary)"><Headset /></el-icon>
            <el-text type="primary" tag="b" size="small">
              听力原文（点击任意段落跳转精听）
            </el-text>
          </el-space>
        </template>
        <div class="transcript-body">
          <p
            v-for="(para, idx) in transcriptList"
            :key="idx"
            class="transcript-para"
            :class="{ 'is-active': activeParaIdx === idx }"
            @click="playParagraph(idx)"
          >
            {{ para }}
          </p>
        </div>
      </el-collapse-item>
    </el-collapse>

    <!-- CET Questions List -->
    <div class="cet-question-list">
      <div
        v-for="q in item.questions"
        :id="`cet-q-${q.id}`"
        :key="q.id"
        class="cet-question-block"
        :class="{
          'is-focused': mode === 'practice' && focusedQuestionId === q.id,
          'is-review-correct': mode === 'review' && q.is_correct === true,
          'is-review-wrong': mode === 'review' && q.is_correct === false,
        }"
        @click="handleQuestionFocus(q.id)"
      >
        <div class="cet-question-row">
          <span
            class="cet-q-no"
            :class="{
              'is-interactive': mode === 'practice',
              'is-focused': mode === 'practice' && focusedQuestionId === q.id,
            }"
            :title="mode === 'practice' ? '点击定位键盘答题焦点' : undefined"
          >
            {{ q.display_no ?? q.order_in_group }}.
          </span>

          <div class="cet-q-content">
            <div v-if="isQuestionStemVisible(q.id)" class="cet-q-stem">
              {{ q.stem }}
            </div>

            <!-- Options grid: vertical-first 2x2 (A/B left, C/D right) when short, 1-col when long -->
            <div
              class="cet-options-grid"
              :class="{ 'is-two-col': isTwoColumn(q.options) }"
            >
              <div
                v-for="opt in q.options || []"
                :key="opt.label"
                class="cet-option-item"
                :class="{
                  'is-interactive': mode === 'practice',
                  'is-browse': mode === 'browse',
                  'is-selected': mode === 'practice' && answers?.[q.id] === opt.label,
                  'is-print-selected':
                    mode === 'practice' &&
                    showAnswersInPrint !== false &&
                    answers?.[q.id] === opt.label,
                  'is-correct':
                    (mode === 'review' || (mode === 'browse' && showAnswers)) &&
                    opt.label === q.correct_answer,
                  'is-print-correct':
                    (mode === 'review' || (mode === 'browse' && showAnswers)) &&
                    showAnswersInPrint !== false &&
                    opt.label === q.correct_answer,
                  'is-wrong':
                    mode === 'review' &&
                    answers?.[q.id] === opt.label &&
                    opt.label !== q.correct_answer,
                }"
                @click="handleOptionClick(q.id, opt.label)"
              >
                <span class="cet-opt-label">{{ opt.label }})</span>
                <span class="cet-opt-text">{{ opt.text }}</span>
              </div>
            </div>

            <div
              v-if="mode === 'review'"
              class="cet-review-meta"
              :class="{ 'no-print': showAnswersInPrint === false }"
            >
              <el-space :size="12" wrap>
                <el-text size="small">
                  你的选择：
                  <el-text size="small" tag="b" :type="q.is_correct ? 'success' : 'danger'">
                    {{ answers?.[q.id] || '未作答' }}
                  </el-text>
                </el-text>
                <el-text size="small">
                  正确答案：
                  <el-text size="small" tag="b" type="success">{{ q.correct_answer }}</el-text>
                </el-text>
                <el-button
                  v-if="q.audio_start_sec != null"
                  class="no-print"
                  size="small"
                  type="primary"
                  link
                  :icon="Headset"
                  @click="playQuestionAudio(q.audio_start_sec, q.audio_end_sec)"
                >
                  听本题读题
                </el-button>
                <el-button
                  class="no-print"
                  size="small"
                  link
                  :type="q.is_bookmarked ? 'warning' : 'info'"
                  @click="emit('toggle-bookmark', q)"
                >
                  <el-icon style="margin-right: 2px">
                    <StarFilled v-if="q.is_bookmarked" />
                    <Star v-else />
                  </el-icon>
                  {{ q.is_bookmarked ? '已收藏' : '收藏' }}
                </el-button>
                <el-button
                  class="no-print"
                  size="small"
                  link
                  :type="q.is_in_wrong_book ? 'danger' : 'info'"
                  @click="emit('toggle-wrong-book', q)"
                >
                  {{ q.is_in_wrong_book ? '在错题本' : '加入错题本' }}
                </el-button>
              </el-space>
            </div>
            <div
              v-else-if="mode === 'browse' && showAnswers && (q.correct_answer || q.explanation)"
              class="cet-review-meta"
              :class="{ 'no-print': showAnswersInPrint === false }"
            >
              <el-space :size="12" wrap>
                <el-text v-if="q.correct_answer" size="small">
                  参考答案：
                  <el-text size="small" tag="b" type="success">{{ q.correct_answer }}</el-text>
                </el-text>
                <el-button
                  v-if="q.audio_start_sec != null"
                  class="no-print"
                  size="small"
                  type="primary"
                  link
                  :icon="Headset"
                  @click="playQuestionAudio(q.audio_start_sec, q.audio_end_sec)"
                >
                  听本题读题
                </el-button>
              </el-space>
              <div v-if="q.explanation" class="cet-browse-explanation">
                {{ q.explanation }}
              </div>
            </div>
          </div>

          <div class="cet-q-actions no-print">
            <el-tooltip
              v-if="mode === 'browse' && q.stem && !showStems && !groupShowStems"
              :content="revealedStemIds.has(q.id) ? '隐藏本题题干' : '显示本题题干'"
              placement="top"
            >
              <el-button
                circle
                size="small"
                :type="revealedStemIds.has(q.id) ? 'primary' : 'default'"
                plain
                :icon="revealedStemIds.has(q.id) ? Hide : View"
                @click="toggleQuestionStem(q.id)"
              />
            </el-tooltip>
            <el-tooltip
              v-if="item.audio_url && q.audio_start_sec != null && !(strictMock && mode === 'practice')"
              :content="`播放第 ${q.display_no ?? q.order_in_group} 题读题`"
              placement="top"
            >
              <el-button
                circle
                size="small"
                type="primary"
                plain
                :icon="Headset"
                @click="playQuestionAudio(q.audio_start_sec, q.audio_end_sec)"
              />
            </el-tooltip>
            <el-tooltip
              v-if="mode === 'practice'"
              :content="flaggedIds?.has(q.id) ? '取消存疑标记' : '标记存疑'"
              placement="top"
            >
              <el-button
                circle
                size="small"
                :type="flaggedIds?.has(q.id) ? 'warning' : 'default'"
                plain
                :icon="Flag"
                @click="emit('toggle-flag', q.id)"
              />
            </el-tooltip>
          </div>
        </div>
      </div>
    </div>
  </div>
</template>

<style scoped>
.cet-listening-group {
  margin-bottom: 18px;
}

.cet-group-intro-row {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 12px;
  margin: 14px 0 8px;
  flex-wrap: wrap;
}

.cet-group-intro {
  font-family: 'Times New Roman', Georgia, serif;
  font-style: italic;
  font-weight: 700;
  font-size: 15.5px;
  color: var(--cet-paper-ink);
}

.cet-transcript-collapse {
  margin-bottom: 10px;
  border-radius: 6px;
  overflow: hidden;
}

.transcript-body {
  display: flex;
  flex-direction: column;
  gap: 6px;
}

.transcript-para {
  font-family: 'Times New Roman', Georgia, serif;
  font-size: 14px;
  line-height: 1.7;
  padding: 6px 10px;
  margin: 0;
  border-radius: 4px;
  cursor: pointer;
  color: var(--el-text-color-primary);
  transition: background-color 0.15s;
}

.transcript-para:hover {
  background-color: var(--el-color-primary-light-9);
}

.transcript-para.is-active {
  background-color: var(--el-color-primary);
  color: #fff;
}

.cet-question-list {
  display: flex;
  flex-direction: column;
  gap: 8px;
}

.cet-question-block {
  scroll-margin-top: 96px;
  padding: 4px 6px;
  border-radius: 6px;
  break-inside: avoid;
  transition: background-color 0.15s ease;
}

.cet-question-block.is-focused {
  background-color: color-mix(in srgb, var(--el-color-primary) 5%, transparent);
}

.cet-question-block.is-review-correct {
  background-color: rgba(103, 194, 58, 0.06);
}

.cet-question-block.is-review-wrong {
  background-color: rgba(245, 108, 108, 0.06);
}

.cet-question-row {
  display: flex;
  align-items: flex-start;
  gap: 8px;
}

.cet-q-no {
  position: relative;
  display: inline-flex;
  align-items: center;
  justify-content: center;
  font-family: 'Times New Roman', Georgia, serif;
  font-weight: 700;
  font-size: 15.5px;
  color: var(--cet-paper-ink);
  min-width: 28px;
  padding: 0 4px;
  border-radius: 5px;
  line-height: 1.58;
  flex-shrink: 0;
  transition: background-color 0.15s ease, color 0.15s ease, box-shadow 0.15s ease;
}

.cet-q-no.is-interactive {
  cursor: pointer;
}

.cet-q-no.is-interactive:hover:not(.is-focused) {
  background-color: var(--el-color-primary-light-9);
  color: var(--el-color-primary);
}

.cet-q-no.is-focused {
  background-color: var(--el-color-primary);
  color: #fff;
  box-shadow: 0 0 0 2.5px var(--el-color-primary-light-7);
}

.cet-q-no.is-focused::before {
  content: '';
  position: absolute;
  left: -7px;
  top: 50%;
  transform: translateY(-50%);
  width: 0;
  height: 0;
  border-top: 4px solid transparent;
  border-bottom: 4px solid transparent;
  border-left: 5px solid var(--el-color-primary);
}

.cet-q-content {
  flex: 1;
  min-width: 0;
}

.cet-q-stem {
  font-family: 'Times New Roman', Georgia, serif;
  font-size: 15.5px;
  font-weight: 600;
  color: var(--cet-paper-ink);
  line-height: 1.58;
  margin-bottom: 3px;
}

.cet-options-grid {
  display: grid;
  grid-template-columns: 1fr;
  gap: 2px 24px;
}

/* Official CET vertical-first 2x2 layout: A)/B) in left col, C)/D) in right col */
.cet-options-grid.is-two-col {
  grid-template-columns: repeat(2, minmax(0, 1fr));
  grid-template-rows: repeat(2, auto);
  grid-auto-flow: column;
}

.cet-option-item {
  font-family: 'Times New Roman', Georgia, serif;
  font-size: 15.5px;
  line-height: 1.58;
  color: var(--cet-paper-ink-soft);
  display: flex;
  align-items: baseline;
  gap: 6px;
  padding: 2px 8px;
  border-radius: 4px;
  border: 1px solid transparent;
  transition: all 0.15s;
}

.cet-option-item.is-interactive,
.cet-option-item.is-browse {
  cursor: pointer;
}

.cet-option-item.is-interactive:hover {
  background-color: var(--el-color-primary-light-9);
  border-color: var(--el-color-primary-light-7);
}

.cet-option-item.is-browse:hover {
  background-color: var(--el-fill-color-lighter);
}

.cet-option-item.is-selected {
  background-color: var(--el-color-primary-light-9);
  border-color: var(--el-color-primary);
  color: var(--el-color-primary-dark-2);
  font-weight: 600;
}

.cet-option-item.is-correct {
  background-color: var(--el-color-success-light-9);
  border-color: var(--el-color-success);
  color: var(--el-color-success-dark-2);
  font-weight: 600;
}

.cet-option-item.is-wrong {
  background-color: var(--el-color-danger-light-9);
  border-color: var(--el-color-danger);
  color: var(--el-color-danger-dark-2);
}

.cet-opt-label {
  font-weight: 400;
  min-width: 20px;
  flex-shrink: 0;
}

.cet-review-meta {
  margin-top: 6px;
  padding-top: 4px;
  border-top: 1px dashed var(--el-border-color-lighter);
}

.cet-browse-explanation {
  margin-top: 4px;
  font-size: 13px;
  line-height: 1.6;
  color: var(--el-text-color-secondary);
  white-space: pre-wrap;
}

.cet-q-actions {
  flex-shrink: 0;
  display: flex;
  align-items: center;
  gap: 4px;
}

@media (max-width: 640px) {
  .cet-options-grid.is-two-col {
    grid-template-columns: 1fr;
    grid-template-rows: auto;
    grid-auto-flow: row;
  }
}

@media print {
  .cet-question-block {
    padding: 2px 0;
    background: transparent !important;
  }

  .cet-q-no.is-focused {
    background: transparent !important;
    color: #111 !important;
    box-shadow: none !important;
    padding: 0 !important;
  }

  .cet-q-no.is-focused::before {
    display: none !important;
  }

  .cet-option-item {
    padding: 1px 0;
    border-color: transparent !important;
    background: transparent !important;
    color: #111 !important;
  }

  .cet-option-item.is-print-correct,
  .cet-option-item.is-print-selected {
    font-weight: 700;
    text-decoration: underline;
  }

  .cet-option-item.is-print-selected::after {
    content: ' ✓';
    text-decoration: none;
  }
}
</style>
