import { computed, ref } from 'vue'
import { defineStore } from 'pinia'
import { useStorage } from '@vueuse/core'
import {
  computeStrokeBounds,
  type InkStroke,
  type InkTool,
} from '@/utils/inkStroke'

export const PEN_COLORS = [
  { label: '批改红', value: '#dc2626' },
  { label: '钢笔蓝', value: '#2563eb' },
  { label: '墨黑', value: '#1e293b' },
  { label: '标记绿', value: '#16a34a' },
  { label: '批注紫', value: '#7c3aed' },
  { label: '橙色', value: '#ea580c' },
] as const

export const HIGHLIGHTER_COLORS = [
  { label: '荧光黄', value: '#fde047' },
  { label: '荧光绿', value: '#86efac' },
  { label: '荧光粉', value: '#f9a8d4' },
  { label: '荧光蓝', value: '#7dd3fc' },
  { label: '荧光橙', value: '#fdba74' },
] as const

export const PEN_SIZE_PRESETS = [2, 3.2, 5, 7.5] as const
export const HIGHLIGHTER_SIZE_PRESETS = [14, 18, 24] as const

const STORAGE_PREFIX = 'yaet_ink_v1:'
const MAX_HISTORY = 50

export const usePaperInkStore = defineStore('paperInk', () => {
  // User preferences persisted globally
  const penColor = useStorage<string>('yaet_ink_pen_color', '#dc2626')
  const penSize = useStorage<number>('yaet_ink_pen_size', 3.2)
  const highlighterColor = useStorage<string>('yaet_ink_hl_color', '#fde047')
  const highlighterSize = useStorage<number>('yaet_ink_hl_size', 18)
  const pressureEnabled = useStorage<boolean>('yaet_ink_pressure', true)
  const eraserRadius = useStorage<number>('yaet_ink_eraser_radius', 14)

  // Active workspace state
  const activeTool = ref<InkTool>('cursor')
  const stylusEraserActive = ref<boolean>(false)
  const visible = ref<boolean>(true)
  const currentKey = ref<string>('')
  const strokes = ref<InkStroke[]>([])
  const undoStack = ref<InkStroke[][]>([])
  const redoStack = ref<InkStroke[][]>([])

  const hasStrokes = computed(() => strokes.value.length > 0)
  const canUndo = computed(() => undoStack.value.length > 0)
  const canRedo = computed(() => redoStack.value.length > 0)
  const isDrawingMode = computed(() => activeTool.value !== 'cursor')

  function persistCurrent() {
    if (!currentKey.value || typeof window === 'undefined') return
    const storageKey = `${STORAGE_PREFIX}${currentKey.value}`
    try {
      if (strokes.value.length === 0) {
        window.localStorage.removeItem(storageKey)
      } else {
        window.localStorage.setItem(storageKey, JSON.stringify(strokes.value))
      }
    } catch {
      // Ignore quota exceeded errors gracefully
    }
  }

  function loadDocument(key: string) {
    const normalized = key.trim()
    if (normalized === currentKey.value) return
    currentKey.value = normalized
    undoStack.value = []
    redoStack.value = []
    activeTool.value = 'cursor'
    visible.value = true

    if (!normalized || typeof window === 'undefined') {
      strokes.value = []
      return
    }

    try {
      const raw = window.localStorage.getItem(`${STORAGE_PREFIX}${normalized}`)
      if (!raw) {
        strokes.value = []
        return
      }
      const parsed = JSON.parse(raw)
      if (Array.isArray(parsed)) {
        strokes.value = parsed
          .filter((s) => s && Array.isArray(s.points) && s.points.length > 0)
          .map((s) => ({
            ...s,
            bounds:
              Array.isArray(s.bounds) && s.bounds.length === 4
                ? s.bounds
                : computeStrokeBounds(s.points, (s.size || 3) * 0.6),
          }))
      } else {
        strokes.value = []
      }
    } catch {
      strokes.value = []
    }
  }

  function pushUndoSnapshot() {
    undoStack.value.push([...strokes.value])
    if (undoStack.value.length > MAX_HISTORY) {
      undoStack.value.shift()
    }
    redoStack.value = []
  }

  function setTool(tool: InkTool) {
    if (tool === 'eraser' && !hasStrokes.value) return
    activeTool.value = tool
    if (tool !== 'cursor' && !visible.value) {
      visible.value = true
    }
  }

  function setStylusEraserActive(active: boolean) {
    stylusEraserActive.value = active
  }

  function addStroke(stroke: InkStroke) {
    pushUndoSnapshot()
    strokes.value = [...strokes.value, stroke]
    persistCurrent()
  }

  function eraseStrokesByIds(ids: Set<string>) {
    if (ids.size === 0) return
    const next = strokes.value.filter((s) => !ids.has(s.id))
    if (next.length === strokes.value.length) return
    pushUndoSnapshot()
    strokes.value = next
    if (next.length === 0 && activeTool.value === 'eraser') {
      activeTool.value = 'cursor'
    }
    persistCurrent()
  }

  function undo() {
    const prev = undoStack.value.pop()
    if (!prev) return
    redoStack.value.push([...strokes.value])
    strokes.value = prev
    if (strokes.value.length === 0 && activeTool.value === 'eraser') {
      activeTool.value = 'cursor'
    }
    persistCurrent()
  }

  function redo() {
    const next = redoStack.value.pop()
    if (!next) return
    undoStack.value.push([...strokes.value])
    strokes.value = next
    persistCurrent()
  }

  function clearAll() {
    if (strokes.value.length === 0) return
    pushUndoSnapshot()
    strokes.value = []
    if (activeTool.value === 'eraser') {
      activeTool.value = 'cursor'
    }
    persistCurrent()
  }

  function toggleVisible() {
    visible.value = !visible.value
    if (!visible.value && activeTool.value !== 'cursor') {
      activeTool.value = 'cursor'
    }
  }

  return {
    penColor,
    penSize,
    highlighterColor,
    highlighterSize,
    pressureEnabled,
    eraserRadius,
    activeTool,
    stylusEraserActive,
    visible,
    currentKey,
    strokes,
    hasStrokes,
    canUndo,
    canRedo,
    isDrawingMode,
    loadDocument,
    setTool,
    setStylusEraserActive,
    addStroke,
    eraseStrokesByIds,
    undo,
    redo,
    clearAll,
    toggleVisible,
  }
})
