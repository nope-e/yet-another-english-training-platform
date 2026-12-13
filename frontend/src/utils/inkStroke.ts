export type InkTool = 'cursor' | 'pen' | 'highlighter' | 'eraser'

/** Compact tuple: [x, y, pressure (0..1)] */
export type InkPoint = [number, number, number]

export interface InkStroke {
  id: string
  tool: 'pen' | 'highlighter'
  color: string
  size: number
  opacity: number
  pressureEnabled: boolean
  points: InkPoint[]
  /** Cached bounding box in paper logical coordinates */
  bounds: [number, number, number, number] // [minX, minY, maxX, maxY]
}

export interface StrokeOutlineOptions {
  size: number
  thinning: number
  smoothing: number
  streamline: number
  simulatePressure: boolean
}

const PI = Math.PI

function dist(ax: number, ay: number, bx: number, by: number): number {
  return Math.hypot(bx - ax, by - ay)
}

function lerp(a: number, b: number, t: number): number {
  return a + (b - a) * t
}

function r1(n: number): number {
  return Math.round(n * 10) / 10
}

/**
 * Compute bounding box [minX, minY, maxX, maxY] for a list of InkPoints,
 * padded by half the stroke size for accurate eraser hit-testing.
 */
export function computeStrokeBounds(
  points: InkPoint[],
  pad = 0,
): [number, number, number, number] {
  if (points.length === 0) return [0, 0, 0, 0]
  let minX = Infinity
  let minY = Infinity
  let maxX = -Infinity
  let maxY = -Infinity
  for (let i = 0; i < points.length; i++) {
    const p = points[i]!
    if (p[0] < minX) minX = p[0]
    if (p[1] < minY) minY = p[1]
    if (p[0] > maxX) maxX = p[0]
    if (p[1] > maxY) maxY = p[1]
  }
  return [minX - pad, minY - pad, maxX + pad, maxY + pad]
}

/**
 * Generate a smooth, pressure-sensitive filled SVG path `d` string from InkPoints.
 * Inspired by variable-width calligraphic/freehand polygon outlining.
 */
export function getStrokeSvgPath(
  rawPoints: InkPoint[],
  opts: {
    tool: 'pen' | 'highlighter'
    size: number
    pressureEnabled: boolean
  },
): string {
  const n = rawPoints.length
  if (n === 0) return ''

  const size = Math.max(1, opts.size)
  const thinning = opts.pressureEnabled ? (opts.tool === 'pen' ? 0.62 : 0.22) : 0
  const streamline = opts.tool === 'pen' ? 0.42 : 0.55

  // Single tap / dot -> crisp circle
  if (n === 1) {
    const [x, y, p] = rawPoints[0]!
    const radius = Math.max(0.6, computeRadius(size, thinning, opts.pressureEnabled ? p : 0.5))
    return circlePath(x, y, radius)
  }

  // 1. Streamline points to remove micro-jitter while preserving responsiveness
  const pts: Array<{ x: number; y: number; pressure: number; dist: number }> = []
  const first = rawPoints[0]!
  pts.push({
    x: first[0],
    y: first[1],
    pressure: opts.pressureEnabled ? clampPressure(first[2]) : 0.5,
    dist: 0,
  })

  const t = 1 - streamline * 0.72
  for (let i = 1; i < n; i++) {
    const curr = rawPoints[i]!
    const prev = pts[pts.length - 1]!
    const x = lerp(prev.x, curr[0], t)
    const y = lerp(prev.y, curr[1], t)
    const d = dist(prev.x, prev.y, x, y)
    // Skip duplicate / sub-pixel points except the very last point
    if (d < 0.35 && i < n - 1) continue
    const pressure = opts.pressureEnabled
      ? lerp(prev.pressure, clampPressure(curr[2]), 0.45)
      : 0.5
    pts.push({ x, y, pressure, dist: d })
  }

  if (pts.length === 1) {
    const p0 = pts[0]!
    const radius = Math.max(0.6, computeRadius(size, thinning, p0.pressure))
    return circlePath(p0.x, p0.y, radius)
  }

  // Check if total stroke length is tiny (dot with slight wobble)
  let totalLen = 0
  for (let i = 1; i < pts.length; i++) totalLen += pts[i]!.dist
  if (totalLen < size * 0.15) {
    const p0 = pts[0]!
    const radius = Math.max(0.6, computeRadius(size, thinning, p0.pressure))
    return circlePath(p0.x, p0.y, radius)
  }

  // 2. Build left & right contour points using smoothed per-vertex tangents
  const leftPts: Array<[number, number]> = []
  const rightPts: Array<[number, number]> = []
  const radii: number[] = []

  for (let i = 0; i < pts.length; i++) {
    const p = pts[i]!
    const prev = pts[Math.max(0, i - 1)]!
    const next = pts[Math.min(pts.length - 1, i + 1)]!

    let dx = next.x - prev.x
    let dy = next.y - prev.y
    const len = Math.hypot(dx, dy)
    if (len < 1e-4) {
      dx = 1
      dy = 0
    } else {
      dx /= len
      dy /= len
    }

    // Gentle taper at start/end for pen strokes
    let r = computeRadius(size, thinning, p.pressure)
    if (opts.tool === 'pen' && opts.pressureEnabled) {
      if (i === 0) r *= 0.82
      else if (i === pts.length - 1) r *= 0.78
    }
    r = Math.max(0.5, r)
    radii.push(r)

    // Perpendicular unit normal
    const nx = -dy
    const ny = dx
    leftPts.push([p.x + nx * r, p.y + ny * r])
    rightPts.push([p.x - nx * r, p.y - ny * r])
  }

  // 3. Build rounded start cap and end cap
  // leftPts[i] is at +90deg (clockwise in SVG y-down) from tangent; rightPts[i] is at -90deg.
  // At end: sweep from leftPts[end] -> outward (+tangent) -> rightPts[end] (delta = -PI).
  // At start: sweep from rightPts[0] -> outward (-tangent) -> leftPts[0] (delta = -PI).
  const endIdx = pts.length - 1
  const endCap = buildCap(pts[endIdx]!, leftPts[endIdx]!, radii[endIdx]!)
  const startCap = buildCap(pts[0]!, rightPts[0]!, radii[0]!)

  // Combine closed outline: left side forward -> end cap -> right side reversed -> start cap
  const outline: Array<[number, number]> = [
    ...leftPts,
    ...endCap,
    ...rightPts.slice().reverse(),
    ...startCap,
  ]

  return polygonToSmoothSvgPath(outline)
}

function clampPressure(p: number): number {
  if (!Number.isFinite(p) || p <= 0) return 0.5
  return Math.min(1, Math.max(0.08, p))
}

function computeRadius(size: number, thinning: number, pressure: number): number {
  // Center around pressure = 0.5 -> radius = size / 2
  const factor = 1 + thinning * (pressure - 0.5) * 1.4
  return Math.max(0.5, (size * 0.5) * Math.max(0.28, Math.min(1.65, factor)))
}

function circlePath(cx: number, cy: number, r: number): string {
  const x = r1(cx)
  const y = r1(cy)
  const rad = r1(r)
  return `M ${r1(x - rad)} ${y} A ${rad} ${rad} 0 1 0 ${r1(x + rad)} ${y} A ${rad} ${rad} 0 1 0 ${r1(x - rad)} ${y} Z`
}

function buildCap(
  center: { x: number; y: number },
  fromPt: [number, number],
  radius: number,
): Array<[number, number]> {
  const steps = 6
  const startAngle = Math.atan2(fromPt[1] - center.y, fromPt[0] - center.x)
  const cap: Array<[number, number]> = []
  for (let i = 1; i < steps; i++) {
    const a = startAngle - (PI * i) / steps
    cap.push([center.x + Math.cos(a) * radius, center.y + Math.sin(a) * radius])
  }
  return cap
}

function polygonToSmoothSvgPath(points: Array<[number, number]>): string {
  const len = points.length
  if (len < 3) return ''

  const p0 = points[0]!
  const p1 = points[1]!
  const startMidX = (p0[0] + p1[0]) * 0.5
  const startMidY = (p0[1] + p1[1]) * 0.5

  let d = `M ${r1(startMidX)} ${r1(startMidY)}`
  for (let i = 1; i < len; i++) {
    const curr = points[i]!
    const next = points[(i + 1) % len]!
    const midX = (curr[0] + next[0]) * 0.5
    const midY = (curr[1] + next[1]) * 0.5
    d += ` Q ${r1(curr[0])} ${r1(curr[1])} ${r1(midX)} ${r1(midY)}`
  }
  d += ` Q ${r1(p0[0])} ${r1(p0[1])} ${r1(startMidX)} ${r1(startMidY)} Z`
  return d
}

/**
 * Derive a smooth pressure value for a PointerEvent.
 * - Real stylus (`pointerType === 'pen'`): uses hardware `e.pressure`.
 * - Mouse / Touch: simulates subtle velocity-based pressure when `simulateForMouse` is true.
 */
export function resolvePointerPressure(
  e: PointerEvent,
  prevPoint: InkPoint | null,
  prevTime: number,
  now: number,
  currentX: number,
  currentY: number,
): number {
  if (e.pointerType === 'pen' && e.pressure > 0 && e.pressure !== 0.5) {
    return clampPressure(e.pressure)
  }
  if (e.pointerType === 'pen' && e.pressure > 0) {
    return clampPressure(e.pressure)
  }

  // Velocity-based simulated pressure for mouse / trackpad / finger
  if (!prevPoint) return 0.52
  const dt = Math.max(4, now - prevTime)
  const d = dist(prevPoint[0], prevPoint[1], currentX, currentY)
  const velocity = d / dt // px per ms
  // Slower movement -> slightly heavier pressure (up to 0.78), faster -> lighter (down to 0.24)
  const target = Math.max(0.24, Math.min(0.78, 0.72 - velocity * 0.26))
  return lerp(prevPoint[2], target, 0.35)
}

/**
 * Fast segment-to-stroke hit test for the stroke eraser.
 */
export function doesEraserHitStroke(
  stroke: InkStroke,
  ax: number,
  ay: number,
  bx: number,
  by: number,
  eraserRadius: number,
): boolean {
  const [minX, minY, maxX, maxY] = stroke.bounds
  const segMinX = Math.min(ax, bx) - eraserRadius
  const segMaxX = Math.max(ax, bx) + eraserRadius
  const segMinY = Math.min(ay, by) - eraserRadius
  const segMaxY = Math.max(ay, by) + eraserRadius

  // Fast AABB rejection
  if (segMaxX < minX || segMinX > maxX || segMaxY < minY || segMinY > maxY) {
    return false
  }

  const threshold = eraserRadius + stroke.size * 0.55
  const thresholdSq = threshold * threshold
  const pts = stroke.points

  if (pts.length === 1) {
    const p = pts[0]!
    return pointToSegmentDistSq(p[0], p[1], ax, ay, bx, by) <= thresholdSq
  }

  for (let i = 0; i < pts.length; i++) {
    const p = pts[i]!
    if (pointToSegmentDistSq(p[0], p[1], ax, ay, bx, by) <= thresholdSq) {
      return true
    }
    // Also check midpoint between consecutive stroke points for long fast strokes
    if (i > 0) {
      const prev = pts[i - 1]!
      const mx = (prev[0] + p[0]) * 0.5
      const my = (prev[1] + p[1]) * 0.5
      if (pointToSegmentDistSq(mx, my, ax, ay, bx, by) <= thresholdSq) {
        return true
      }
    }
  }

  return false
}

function pointToSegmentDistSq(
  px: number,
  py: number,
  ax: number,
  ay: number,
  bx: number,
  by: number,
): number {
  const dx = bx - ax
  const dy = by - ay
  const lenSq = dx * dx + dy * dy
  if (lenSq < 1e-6) {
    const ex = px - ax
    const ey = py - ay
    return ex * ex + ey * ey
  }
  let t = ((px - ax) * dx + (py - ay) * dy) / lenSq
  t = Math.max(0, Math.min(1, t))
  const projX = ax + t * dx
  const projY = ay + t * dy
  const ex = px - projX
  const ey = py - projY
  return ex * ex + ey * ey
}
