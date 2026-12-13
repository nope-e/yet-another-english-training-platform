<script setup lang="ts">
import { onBeforeUnmount, onMounted, ref, watch } from 'vue'
import * as echarts from 'echarts'
import type { ScoreTrendPoint } from '@/types'

const props = defineProps<{
  points: ScoreTrendPoint[]
}>()

const chartRef = ref<HTMLDivElement | null>(null)
let instance: echarts.ECharts | null = null

function render() {
  if (!chartRef.value) return
  if (!instance) {
    instance = echarts.init(chartRef.value)
  }
  const labels = props.points.map((p) => {
    const d = new Date(p.submitted_at)
    return `${d.getMonth() + 1}/${d.getDate()}`
  })
  const scores = props.points.map((p) => p.scaled_score)

  instance.setOption({
    tooltip: {
      trigger: 'axis',
      formatter: (params: any) => {
        const idx = params[0]?.dataIndex ?? 0
        const pt = props.points[idx]
        if (!pt) return ''
        return `<div style="font-size:12px">
          <div style="font-weight:600;margin-bottom:4px">${pt.title}</div>
          <div>710 估分：<b>${pt.scaled_score}</b></div>
          <div>正确率：<b>${pt.accuracy}%</b></div>
        </div>`
      },
    },
    grid: { top: 24, right: 20, bottom: 28, left: 46 },
    xAxis: {
      type: 'category',
      data: labels,
      axisLine: { lineStyle: { color: '#cbd5e1' } },
      axisLabel: { color: '#64748b' },
    },
    yAxis: {
      type: 'value',
      min: 0,
      max: 710,
      splitLine: { lineStyle: { color: '#f1f5f9' } },
      axisLabel: { color: '#64748b' },
    },
    series: [
      {
        name: '710分制估分',
        type: 'line',
        smooth: true,
        symbolSize: 8,
        data: scores,
        itemStyle: { color: '#3b5bdb' },
        areaStyle: {
          color: new echarts.graphic.LinearGradient(0, 0, 0, 1, [
            { offset: 0, color: 'rgba(59, 91, 219, 0.25)' },
            { offset: 1, color: 'rgba(59, 91, 219, 0.02)' },
          ]),
        },
        markLine: {
          silent: true,
          symbol: 'none',
          lineStyle: { type: 'dashed', color: '#10b981' },
          data: [{ yAxis: 425, name: '及格线 425' }],
        },
      },
    ],
  })
}

function handleResize() {
  instance?.resize()
}

onMounted(() => {
  render()
  window.addEventListener('resize', handleResize)
})

watch(() => props.points, render, { deep: true })

onBeforeUnmount(() => {
  window.removeEventListener('resize', handleResize)
  instance?.dispose()
})
</script>

<template>
  <div ref="chartRef" class="w-full h-64" />
</template>
