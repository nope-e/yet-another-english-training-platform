import { computed, ref } from 'vue'
import { defineStore } from 'pinia'
import { useStorage } from '@vueuse/core'

export const MIN_PAPER_ZOOM = 50
export const MAX_PAPER_ZOOM = 200
export const STEP_PAPER_ZOOM = 10
export const DEFAULT_PAPER_ZOOM = 100
export const PAPER_ZOOM_PRESETS = [75, 90, 100, 125, 150, 175, 200] as const

function clampZoom(value: number): number {
  return Math.min(MAX_PAPER_ZOOM, Math.max(MIN_PAPER_ZOOM, value))
}

export const usePaperZoomStore = defineStore('paperZoom', () => {
  const storedZoom = useStorage<number>('yaet_paper_zoom', DEFAULT_PAPER_ZOOM)
  const initialZoom = clampZoom(Number(storedZoom.value) || DEFAULT_PAPER_ZOOM)

  // Float target supports continuous trackpad pinch accumulation without rounding loss
  const targetZoom = ref<number>(initialZoom)
  // Smoothly interpolated zoom value for rendering via requestAnimationFrame
  const displayZoom = ref<number>(initialZoom)

  let rafId: number | null = null
  let lastFrameTime = 0

  function animateToTarget(now: number) {
    const dt = lastFrameTime ? Math.min(0.05, (now - lastFrameTime) / 1000) : 1 / 60
    lastFrameTime = now

    const diff = targetZoom.value - displayZoom.value
    if (Math.abs(diff) < 0.05) {
      displayZoom.value = targetZoom.value
      rafId = null
      lastFrameTime = 0
      return
    }

    // Frame-rate-independent exponential smoothing (silky on 60Hz / 120Hz / 144Hz)
    const factor = 1 - Math.exp(-dt * 20)
    displayZoom.value += diff * factor
    rafId = requestAnimationFrame(animateToTarget)
  }

  function startAnimation() {
    if (typeof requestAnimationFrame === 'undefined') {
      displayZoom.value = targetZoom.value
      return
    }
    if (rafId === null) {
      lastFrameTime = 0
      rafId = requestAnimationFrame(animateToTarget)
    }
  }

  const zoomPercent = computed(() => Math.round(targetZoom.value))
  const zoomScale = computed(() => displayZoom.value / 100)
  const canZoomIn = computed(() => zoomPercent.value < MAX_PAPER_ZOOM)
  const canZoomOut = computed(() => zoomPercent.value > MIN_PAPER_ZOOM)
  const isDefaultZoom = computed(() => zoomPercent.value === DEFAULT_PAPER_ZOOM)
  const workspaceRightPadding = computed(
    () => `clamp(20px, calc(100vw - 330px - ${Math.ceil(820 * zoomScale.value)}px), 310px)`,
  )

  function setZoom(value: number) {
    const next = clampZoom(Math.round(value))
    targetZoom.value = next
    storedZoom.value = next
    startAnimation()
  }

  function zoomIn(step = STEP_PAPER_ZOOM) {
    setZoom(zoomPercent.value + step)
  }

  function zoomOut(step = STEP_PAPER_ZOOM) {
    setZoom(zoomPercent.value - step)
  }

  function zoomByWheelDelta(deltaY: number, deltaMode = 0) {
    let normalized = deltaY
    if (deltaMode === 1) {
      normalized *= 16
    } else if (deltaMode === 2) {
      normalized *= 400
    }
    const clampedDelta = Math.max(-160, Math.min(160, normalized))
    const next = clampZoom(targetZoom.value - clampedDelta * 0.07)
    targetZoom.value = next
    storedZoom.value = Math.round(next)
    startAnimation()
  }

  function resetZoom() {
    setZoom(DEFAULT_PAPER_ZOOM)
  }

  return {
    zoomPercent,
    zoomScale,
    canZoomIn,
    canZoomOut,
    isDefaultZoom,
    workspaceRightPadding,
    setZoom,
    zoomIn,
    zoomOut,
    zoomByWheelDelta,
    resetZoom,
  }
})
