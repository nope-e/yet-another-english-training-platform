<script setup lang="ts">
import { computed } from 'vue'
import { Headset } from '@element-plus/icons-vue'
import type { PracticeSessionItem } from '@/types'
import { formatQuestionRange, getPartKeyForGroup, getSectionMeta } from '@/utils/cetPaper'

const props = defineProps<{
  activeItem: PracticeSessionItem | null
  focusedQuestionId?: number | null
  focusedQuestionNo?: string | number | null
  autoNext?: boolean
  showKeyboardControls?: boolean
}>()

const emit = defineEmits<{
  (e: 'jump-question', questionId: number, itemId: number): void
  (e: 'jump-element', elementId: string): void
  (e: 'play-listening', item: PracticeSessionItem): void
  (e: 'update:autoNext', val: boolean): void
  (e: 'focus-jump'): void
}>()

const partTitle = computed(() => {
  if (!props.activeItem) return ''
  const pk = getPartKeyForGroup(props.activeItem.group_type)
  const map = {
    writing: 'Part I Writing',
    listening: 'Part II Listening',
    reading: 'Part III Reading',
    translation: 'Part IV Translation',
  }
  return map[pk]
})

const secLabel = computed(() => {
  if (!props.activeItem) return ''
  const meta = getSectionMeta(props.activeItem)
  return meta.sectionLabel ? `${meta.sectionLabel} · ${meta.subLabel}` : meta.subLabel
})

const lrLabels = computed<string[]>(() => {
  if (props.activeItem?.group_type !== 'long_reading') return []
  return (props.activeItem.content?.paragraphs || []).map((p: { label: string }) => p.label)
})

function toggleFloatingWordBank(itemId: number) {
  window.dispatchEvent(new CustomEvent('cet-toggle-word-bank', { detail: { itemId } }))
}
</script>

<template>
  <div v-if="activeItem" class="cet-context-subbar no-print">
    <div class="subbar-inner">
      <el-space :size="8" wrap>
        <el-tag size="small" type="primary" effect="plain">{{ partTitle }}</el-tag>
        <el-text size="small" tag="b">{{ secLabel }}</el-text>
        <el-tag size="small" type="info" effect="plain">
          {{ formatQuestionRange(activeItem) }}
        </el-tag>
      </el-space>

      <!-- Contextual Quick Jump Pills for the Current Group -->
      <el-space :size="4" wrap class="subbar-actions">
        <!-- Listening: Quick play button -->
        <el-button
          v-if="activeItem.group_type === 'listening' && activeItem.audio_url"
          size="small"
          type="primary"
          plain
          :icon="Headset"
          @click="emit('play-listening', activeItem)"
        >
          播放听力
        </el-button>

        <!-- Banked Cloze: Toggle Floating Word Bank -->
        <el-button
          v-if="activeItem.group_type === 'banked_cloze'"
          size="small"
          plain
          @click="toggleFloatingWordBank(activeItem.item_id)"
        >
          词库 A–O
        </el-button>

        <!-- Long Reading: Quick Paragraph A-N pills -->
        <template v-if="activeItem.group_type === 'long_reading' && lrLabels.length > 0">
          <el-text size="small" type="info">段落:</el-text>
          <el-button
            v-for="lbl in lrLabels"
            :key="lbl"
            size="small"
            text
            bg
            class="mini-jump-btn"
            @click="emit('jump-element', `cet-lr-para-${activeItem.item_id}-${lbl}`)"
          >
            {{ lbl }}
          </el-button>
          <el-divider direction="vertical" />
        </template>

        <!-- Question number pills inside current group -->
        <template v-if="activeItem.group_type !== 'writing' && activeItem.group_type !== 'translation'">
          <el-button
            v-for="q in activeItem.questions"
            :key="q.id"
            size="small"
            :type="focusedQuestionId === q.id ? 'primary' : 'default'"
            :text="focusedQuestionId !== q.id"
            :bg="focusedQuestionId !== q.id"
            class="mini-jump-btn"
            @click="emit('jump-question', q.id, activeItem.item_id)"
          >
            {{ q.display_no ?? q.order_in_group }}
          </el-button>
        </template>

        <!-- Practice keyboard answering status & auto-next toggle -->
        <template v-if="showKeyboardControls">
          <el-divider direction="vertical" />
          <el-tooltip
            content="键盘答题（批注模式下也可用）：直接按选项字母作答 · ↑↓/←→ 或 Tab 切换题号 · Esc / Backspace 清除"
            placement="bottom"
          >
            <el-tag
              v-if="focusedQuestionNo != null"
              size="small"
              type="primary"
              effect="light"
              class="kbd-focus-badge"
              @click="emit('focus-jump')"
            >
              焦点 Q{{ focusedQuestionNo }}
            </el-tag>
          </el-tooltip>
          <label class="auto-next-toggle" title="按键作答后自动跳至下一题">
            <span class="auto-next-label">自动下一题</span>
            <el-switch
              :model-value="autoNext !== false"
              size="small"
              @change="(v: string | number | boolean) => emit('update:autoNext', Boolean(v))"
            />
          </label>
        </template>
      </el-space>
    </div>
  </div>
</template>

<style scoped>
.cet-context-subbar {
  position: sticky;
  top: 49px;
  z-index: 25;
  background-color: var(--el-fill-color-lighter);
  border-bottom: 1px solid var(--el-border-color-lighter);
  padding: 5px 20px;
}

.subbar-inner {
  max-width: 1200px;
  margin: 0 auto;
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 10px;
  flex-wrap: wrap;
}

.mini-jump-btn {
  padding: 0 7px !important;
  height: 22px !important;
  min-width: 24px;
  margin-left: 0 !important;
  font-size: 12px;
}

.kbd-focus-badge {
  cursor: pointer;
  font-weight: 600;
  user-select: none;
}

.auto-next-toggle {
  display: inline-flex;
  align-items: center;
  gap: 5px;
  cursor: pointer;
  user-select: none;
}

.auto-next-label {
  font-size: 12px;
  color: var(--el-text-color-secondary);
}
</style>
