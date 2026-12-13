import { defineStore } from 'pinia'
import { computed, ref } from 'vue'
import type { ExamType, GroupListItem } from '@/types'

export const useBuilderStore = defineStore('builder', () => {
  const examType = ref<ExamType>('cet4')
  const title = ref('')
  const timeLimitMin = ref<number | null>(125)
  const isPublic = ref(false)
  const selectedGroups = ref<GroupListItem[]>([])

  const totalQuestions = computed(() =>
    selectedGroups.value.reduce((acc, g) => acc + g.question_count, 0),
  )

  const selectedIdSet = computed(() => new Set(selectedGroups.value.map((g) => g.id)))

  function toggleGroup(group: GroupListItem) {
    const idx = selectedGroups.value.findIndex((g) => g.id === group.id)
    if (idx >= 0) {
      selectedGroups.value.splice(idx, 1)
    } else {
      selectedGroups.value.push(group)
    }
  }

  function addGroup(group: GroupListItem) {
    if (!selectedIdSet.value.has(group.id)) {
      selectedGroups.value.push(group)
    }
  }

  function removeGroup(groupId: number) {
    selectedGroups.value = selectedGroups.value.filter((g) => g.id !== groupId)
  }

  function moveGroup(index: number, delta: -1 | 1) {
    const target = index + delta
    if (target < 0 || target >= selectedGroups.value.length) return
    const copy = [...selectedGroups.value]
    const current = copy[index]
    const swapped = copy[target]
    if (!current || !swapped) return
    copy[index] = swapped
    copy[target] = current
    selectedGroups.value = copy
  }

  function clear() {
    selectedGroups.value = []
    title.value = ''
  }

  return {
    examType,
    title,
    timeLimitMin,
    isPublic,
    selectedGroups,
    totalQuestions,
    selectedIdSet,
    toggleGroup,
    addGroup,
    removeGroup,
    moveGroup,
    clear,
  }
})
