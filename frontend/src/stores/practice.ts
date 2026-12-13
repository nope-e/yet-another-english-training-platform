import { defineStore } from 'pinia'
import { computed, ref } from 'vue'
import { sessionsApi } from '@/api'
import type { SessionDetail } from '@/types'

export const usePracticeStore = defineStore('practice', () => {
  const session = ref<SessionDetail | null>(null)
  const loading = ref(false)
  const saving = ref(false)
  const lastSavedAt = ref<string | null>(null)
  const activeItemIndex = ref(0)
  const elapsedSec = ref(0)

  // Local map: question_id -> answer_text
  const answers = ref<Record<number, string>>({})
  const dirtyIds = ref<Set<number>>(new Set())
  const flaggedIds = ref<Set<number>>(new Set())

  let saveTimer: ReturnType<typeof setTimeout> | null = null

  const currentItem = computed(() => session.value?.items[activeItemIndex.value] ?? null)

  const answeredCount = computed(() => {
    if (!session.value) return 0
    let count = 0
    for (const item of session.value.items) {
      for (const q of item.questions) {
        const val = answers.value[q.id]
        if (val && val.trim().length > 0) count++
      }
    }
    return count
  })

  const totalQuestionSlots = computed(() => {
    if (!session.value) return 0
    return session.value.items.reduce((sum, item) => sum + item.questions.length, 0)
  })

  async function loadSession(sessionId: number) {
    loading.value = true
    try {
      const detail = await sessionsApi.detail(sessionId)
      hydrate(detail)
      return detail
    } finally {
      loading.value = false
    }
  }

  function hydrate(detail: SessionDetail) {
    session.value = detail
    elapsedSec.value = detail.elapsed_sec
    activeItemIndex.value = 0
    const map: Record<number, string> = {}
    for (const item of detail.items) {
      for (const q of item.questions) {
        if (q.user_answer != null) {
          map[q.id] = q.user_answer
        }
      }
    }
    answers.value = map
    dirtyIds.value = new Set()
    flaggedIds.value = new Set()
  }

  function setAnswer(questionId: number, value: string) {
    answers.value[questionId] = value
    dirtyIds.value.add(questionId)
    scheduleAutoSave()
  }

  function toggleFlag(questionId: number) {
    if (flaggedIds.value.has(questionId)) {
      flaggedIds.value.delete(questionId)
    } else {
      flaggedIds.value.add(questionId)
    }
  }

  function scheduleAutoSave() {
    if (saveTimer) clearTimeout(saveTimer)
    saveTimer = setTimeout(() => {
      void flushSave()
    }, 1800)
  }

  async function flushSave() {
    if (!session.value || session.value.status !== 'in_progress') return
    if (saveTimer) {
      clearTimeout(saveTimer)
      saveTimer = null
    }
    const idsToSave = Array.from(dirtyIds.value)
    if (idsToSave.length === 0 && elapsedSec.value === session.value.elapsed_sec) return

    saving.value = true
    try {
      const payloadAnswers = idsToSave.map((qid) => ({
        question_id: qid,
        answer_text: answers.value[qid] ?? null,
      }))
      await sessionsApi.saveAnswers(session.value.id, {
        elapsed_sec: elapsedSec.value,
        answers: payloadAnswers,
      })
      for (const qid of idsToSave) {
        dirtyIds.value.delete(qid)
      }
      session.value.elapsed_sec = elapsedSec.value
      lastSavedAt.value = new Date().toLocaleTimeString()
    } finally {
      saving.value = false
    }
  }

  async function submitCurrentSession() {
    if (!session.value) return null
    if (saveTimer) {
      clearTimeout(saveTimer)
      saveTimer = null
    }
    const allAnswers = Object.entries(answers.value).map(([qid, text]) => ({
      question_id: Number(qid),
      answer_text: text,
    }))
    const submitted = await sessionsApi.submit(session.value.id, {
      elapsed_sec: elapsedSec.value,
      answers: allAnswers,
    })
    hydrate(submitted)
    return submitted
  }

  return {
    session,
    loading,
    saving,
    lastSavedAt,
    activeItemIndex,
    elapsedSec,
    answers,
    flaggedIds,
    currentItem,
    answeredCount,
    totalQuestionSlots,
    loadSession,
    hydrate,
    setAnswer,
    toggleFlag,
    flushSave,
    submitCurrentSession,
  }
})
