<script setup lang="ts">
import { computed, onBeforeUnmount, onMounted, ref, watch } from 'vue'
import { usePaperInkStore } from '@/stores/paperInk'
import { useThemeStore } from '@/stores/theme'
import {
  computeStrokeBounds,
  doesEraserHitStroke,
  getStrokeSvgPath,
  resolvePointerPressure,
  type InkPoint,
  type InkStroke,
} from '@/utils/inkStroke'

const props = defineProps<{
  inkKey?: string
}>()

const ink = usePaperInkStore()
const theme = useThemeStore()

const svgRef = ref<SVGSVGElement | null>(null)
const sheetWidth = ref(820)
const sheetHeight = ref(1200)

// Active drawing state
const activePointerId = ref<number | null>(null)
const activeStrokeTool = ref<'pen' | 'highlighter' | null>(null)
const activePoints = ref<InkPoint[]>([])
const lastEventTime = ref(0)

// Active erasing state
const isErasing = ref(false)
const lastEraserPos = ref<[number, number] | null>(null)
const pendingErasedIds = ref<Set<string>>(new Set())
const hoverPos = ref<[number, number] | null>(null)

// Memoize SVG path strings per InkStroke object so committed strokes never recompute
const pathCache = new WeakMap<InkStroke, string>()
function getCachedPath(stroke: InkStroke): string {
  const cached = pathCache.get(stroke)
  if (cached !== undefined) return cached
  const d = getStrokeSvgPath(stroke.points, {
    tool: stroke.tool,
    size: stroke.size,
    pressureEnabled: stroke.pressureEnabled,
  })
  pathCache.set(stroke, d)
  return d
}

function resolveDisplayColor(strokeColor: string, tool: 'pen' | 'highlighter'): string {
  // Keep dark charcoal ink readable when switching to dark mode paper
  if (tool === 'pen' && theme.isDark && strokeColor.toLowerCase() === '#1e293b') {
    return '#e2e8f0'
  }
  return strokeColor
}

const visibleHighlighterStrokes = computed(() =>
  ink.strokes
    .filter((s) => s.tool === 'highlighter' && !pendingErasedIds.value.has(s.id))
    .map((s) => ({
      id: s.id,
      color: resolveDisplayColor(s.color, 'highlighter'),
      opacity: s.opacity,
      d: getCachedPath(s),
    })),
)

const visiblePenStrokes = computed(() =>
  ink.strokes
    .filter((s) => s.tool === 'pen' && !pendingErasedIds.value.has(s.id))
    .map((s) => ({
      id: s.id,
      color: resolveDisplayColor(s.color, 'pen'),
      opacity: s.opacity,
      d: getCachedPath(s),
    })),
)

const activePathD = computed(() => {
  if (!activeStrokeTool.value || activePoints.value.length === 0) return ''
  return getStrokeSvgPath(activePoints.value, {
    tool: activeStrokeTool.value,
    size: activeStrokeTool.value === 'pen' ? ink.penSize : ink.highlighterSize,
    pressureEnabled: ink.pressureEnabled,
  })
})

const activeDisplayColor = computed(() => {
  if (!activeStrokeTool.value) return 'transparent'
  const raw = activeStrokeTool.value === 'pen' ? ink.penColor : ink.highlighterColor
  return resolveDisplayColor(raw, activeStrokeTool.value)
})

const highlighterOpacity = computed(() => (theme.isDark ? 0.34 : 0.42))

const isEraserUiActive = computed(
  () => ink.activeTool === 'eraser' || ink.stylusEraserActive || isErasing.value,
)

const overlayCursor = computed(() => {
  if (ink.activeTool === 'cursor') return 'default'
  return 'crosshair'
})

function syncSheetSize() {
  const parent = svgRef.value?.parentElement
  if (!parent) return
  const w = parent.clientWidth
  const h = parent.clientHeight
  if (w > 0) sheetWidth.value = w
  if (h > 0) sheetHeight.value = h
}

let resizeObserver: ResizeObserver | null = null

onMounted(() => {
  syncSheetSize()
  const parent = svgRef.value?.parentElement
  if (parent && typeof ResizeObserver !== 'undefined') {
    resizeObserver = new ResizeObserver(() => {
      syncSheetSize()
    })
    resizeObserver.observe(parent)
  }
})

onBeforeUnmount(() => {
  resizeObserver?.disconnect()
})

watch(
  () => props.inkKey,
  (key) => {
    if (key) {
      ink.loadDocument(key)
    }
  },
  { immediate: true },
)

function toPaperCoords(e: PointerEvent): [number, number] {
  const svg = svgRef.value
  if (!svg) return [0, 0]
  const rect = svg.getBoundingClientRect()
  if (rect.width <= 0 || rect.height <= 0) return [0, 0]
  const x = ((e.clientX - rect.left) / rect.width) * sheetWidth.value
  const y = ((e.clientY - rect.top) / rect.height) * sheetHeight.value
  return [Math.round(x * 10) / 10, Math.round(y * 10) / 10]
}

function isStylusEraserDown(e: PointerEvent): boolean {
  return e.pointerType === 'pen' && (e.button === 5 || (e.buttons & 32) !== 0)
}

function isStylusEraserHeld(e: PointerEvent): boolean {
  return e.pointerType === 'pen' && (e.buttons & 32) !== 0
}

function eraseAlongSegment(ax: number, ay: number, bx: number, by: number) {
  const r = ink.eraserRadius
  let changed = false
  const nextSet = new Set(pendingErasedIds.value)
  for (const stroke of ink.strokes) {
    if (nextSet.has(stroke.id)) continue
    if (doesEraserHitStroke(stroke, ax, ay, bx, by, r)) {
      nextSet.add(stroke.id)
      changed = true
    }
  }
  if (changed) {
    pendingErasedIds.value = nextSet
  }
}

function handlePointerDown(e: PointerEvent) {
  if (ink.activeTool === 'cursor') return
  // Ignore secondary / right-click
  if (e.button === 2) return
  // Single active pointer at a time
  if (activePointerId.value !== null) return

  e.preventDefault()
  syncSheetSize()
  svgRef.value?.setPointerCapture(e.pointerId)
  activePointerId.value = e.pointerId

  const [x, y] = toPaperCoords(e)
  hoverPos.value = [x, y]

  const stylusEraser = isStylusEraserDown(e)
  if (ink.activeTool === 'eraser' || stylusEraser) {
    isErasing.value = true
    if (stylusEraser) ink.setStylusEraserActive(true)
    lastEraserPos.value = [x, y]
    pendingErasedIds.value = new Set()
    eraseAlongSegment(x, y, x, y)
    return
  }

  const tool: 'pen' | 'highlighter' = ink.activeTool === 'highlighter' ? 'highlighter' : 'pen'
  const now = e.timeStamp || performance.now()
  const pressure = ink.pressureEnabled
    ? resolvePointerPressure(e, null, now, now, x, y)
    : 0.5

  activeStrokeTool.value = tool
  activePoints.value = [[x, y, pressure]]
  lastEventTime.value = now
}

function handlePointerMove(e: PointerEvent) {
  const stylusEraser = isStylusEraserHeld(e)
  if (activePointerId.value === null && ink.stylusEraserActive !== stylusEraser) {
    ink.setStylusEraserActive(stylusEraser)
  }

  if (ink.activeTool === 'eraser' || stylusEraser || isErasing.value) {
    hoverPos.value = toPaperCoords(e)
  } else if (activePointerId.value === null) {
    hoverPos.value = null
  }

  if (activePointerId.value !== e.pointerId) return
  e.preventDefault()

  const events = typeof e.getCoalescedEvents === 'function' ? e.getCoalescedEvents() : [e]
  const batch = events.length > 0 ? events : [e]

  if (isErasing.value) {
    for (const ev of batch) {
      const [x, y] = toPaperCoords(ev)
      const prev = lastEraserPos.value ?? [x, y]
      eraseAlongSegment(prev[0], prev[1], x, y)
      lastEraserPos.value = [x, y]
      hoverPos.value = [x, y]
    }
    return
  }

  if (!activeStrokeTool.value) return

  const pts = activePoints.value
  let prevPt = pts.length > 0 ? pts[pts.length - 1]! : null
  let prevTime = lastEventTime.value
  let appended = false

  for (const ev of batch) {
    const [x, y] = toPaperCoords(ev)
    const now = ev.timeStamp || performance.now()
    if (prevPt && Math.hypot(x - prevPt[0], y - prevPt[1]) < 0.7) {
      continue
    }
    const pressure = ink.pressureEnabled
      ? resolvePointerPressure(ev, prevPt, prevTime, now, x, y)
      : 0.5
    const nextPt: InkPoint = [x, y, Math.round(pressure * 1000) / 1000]
    pts.push(nextPt)
    prevPt = nextPt
    prevTime = now
    appended = true
  }

  if (appended) {
    lastEventTime.value = prevTime
    // Trigger shallow reactivity for active stroke path
    activePoints.value = [...pts]
  }
}

function finishPointer(e: PointerEvent) {
  if (activePointerId.value !== e.pointerId) return

  if (svgRef.value?.hasPointerCapture(e.pointerId)) {
    svgRef.value.releasePointerCapture(e.pointerId)
  }
  activePointerId.value = null

  if (isErasing.value) {
    isErasing.value = false
    const stillHeld = isStylusEraserHeld(e)
    ink.setStylusEraserActive(stillHeld)
    if (ink.activeTool !== 'eraser' && !stillHeld) {
      hoverPos.value = null
    }
    lastEraserPos.value = null
    if (pendingErasedIds.value.size > 0) {
      ink.eraseStrokesByIds(pendingErasedIds.value)
      pendingErasedIds.value = new Set()
    }
    return
  }

  if (activeStrokeTool.value && activePoints.value.length > 0) {
    const tool = activeStrokeTool.value
    const size = tool === 'pen' ? ink.penSize : ink.highlighterSize
    const color = tool === 'pen' ? ink.penColor : ink.highlighterColor
    const stroke: InkStroke = {
      id: `${Date.now().toString(36)}-${Math.random().toString(36).slice(2, 7)}`,
      tool,
      color,
      size,
      opacity: tool === 'pen' ? 0.96 : 1,
      pressureEnabled: ink.pressureEnabled,
      points: activePoints.value,
      bounds: computeStrokeBounds(activePoints.value, size * 0.65),
    }
    ink.addStroke(stroke)
  }

  activeStrokeTool.value = null
  activePoints.value = []
}

function handlePointerLeave() {
  if (activePointerId.value === null) {
    hoverPos.value = null
    ink.setStylusEraserActive(false)
  }
}
</script>

<template>
  <svg
    ref="svgRef"
    class="cet-ink-svg"
    :class="{
      'is-interactive': ink.isDrawingMode,
      'is-hidden': !ink.visible,
      'is-dark': theme.isDark,
    }"
    :viewBox="`0 0 ${sheetWidth} ${sheetHeight}`"
    preserveAspectRatio="none"
    :style="{ cursor: overlayCursor }"
    @pointerdown="handlePointerDown"
    @pointermove="handlePointerMove"
    @pointerup="finishPointer"
    @pointercancel="finishPointer"
    @pointerleave="handlePointerLeave"
  >
    <!-- Highlighter layer: multiply in light mode / screen in dark mode so text stays sharp -->
    <g
      v-if="ink.visible"
      class="ink-layer-highlighter"
      :opacity="highlighterOpacity"
    >
      <path
        v-for="s in visibleHighlighterStrokes"
        :key="s.id"
        :d="s.d"
        :fill="s.color"
      />
      <path
        v-if="activeStrokeTool === 'highlighter' && activePathD"
        :d="activePathD"
        :fill="activeDisplayColor"
      />
    </g>

    <!-- Pen layer: crisp pressure-sensitive filled ink outlines -->
    <g v-if="ink.visible" class="ink-layer-pen">
      <path
        v-for="s in visiblePenStrokes"
        :key="s.id"
        :d="s.d"
        :fill="s.color"
        :fill-opacity="s.opacity"
      />
      <path
        v-if="activeStrokeTool === 'pen' && activePathD"
        :d="activePathD"
        :fill="activeDisplayColor"
        fill-opacity="0.96"
      />
    </g>

    <!-- Eraser cursor ring -->
    <circle
      v-if="isEraserUiActive && hoverPos"
      class="ink-eraser-cursor no-print"
      :class="{ 'is-pressing': isErasing }"
      :cx="hoverPos[0]"
      :cy="hoverPos[1]"
      :r="ink.eraserRadius"
    />
  </svg>
</template>

<style scoped>
.cet-ink-svg {
  position: absolute;
  inset: 0;
  width: 100%;
  height: 100%;
  z-index: 15;
  pointer-events: none;
  touch-action: auto;
  overflow: visible;
}

.cet-ink-svg.is-interactive {
  pointer-events: auto;
  touch-action: none;
  user-select: none;
  -webkit-user-select: none;
}

.cet-ink-svg.is-hidden {
  pointer-events: none;
}

.ink-layer-highlighter {
  mix-blend-mode: multiply;
}

.cet-ink-svg.is-dark .ink-layer-highlighter {
  mix-blend-mode: screen;
}

.ink-eraser-cursor {
  fill: rgba(239, 68, 68, 0.08);
  stroke: rgba(239, 68, 68, 0.78);
  stroke-width: 1.5;
  stroke-dasharray: 4 3;
  pointer-events: none;
  transition: fill 0.1s ease, stroke-dasharray 0.1s ease;
}

.ink-eraser-cursor.is-pressing {
  fill: rgba(239, 68, 68, 0.16);
  stroke: rgba(239, 68, 68, 0.95);
  stroke-dasharray: none;
}

@media print {
  .cet-ink-svg.is-hidden {
    display: none !important;
  }

  .ink-layer-highlighter {
    mix-blend-mode: multiply !important;
  }
}
</style>
