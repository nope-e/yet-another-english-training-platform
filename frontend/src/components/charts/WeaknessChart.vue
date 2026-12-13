<script setup lang="ts">
import { onBeforeUnmount, onMounted, ref, watch } from 'vue'
import * as echarts from 'echarts'
import { GROUP_TYPE_LABELS, type WeaknessItem } from '@/types'

const props = defineProps<{
  items: WeaknessItem[]
}>()

const chartRef = ref<HTMLDivElement | null>(null)
let instance: echarts.ECharts | null = null

function render() {
  if (!chartRef.value) return
  if (!instance) {
    instance = echarts.init(chartRef.value)
  }
  const labels = props.items.map((i) => {
    const base = GROUP_TYPE_LABELS[i.group_type] || i.group_type
    return i.sub_category ? `${base}·${i.sub_category}` : base
  })
  const values = props.items.map((i) => i.accuracy)

  instance.setOption({
    tooltip: {
      trigger: 'axis',
      axisPointer: { type: 'shadow' },
      formatter: (params: any) => {
        const idx = params[0]?.dataIndex ?? 0
        const item = props.items[idx]
        if (!item) return ''
        return `<div style="font-size:12px">
          <div style="font-weight:600;margin-bottom:4px">${labels[idx]}</div>
          <div>正确率：<b>${item.accuracy}%</b></div>
          <div>对 ${item.correct} / 共 ${item.attempted} 题</div>
        </div>`
      },
    },
    grid: { top: 16, right: 28, bottom: 24, left: 108 },
    xAxis: {
      type: 'value',
      min: 0,
      max: 100,
      axisLabel: { formatter: '{value}%', color: '#64748b' },
      splitLine: { lineStyle: { color: '#f1f5f9' } },
    },
    yAxis: {
      type: 'category',
      data: labels,
      axisLabel: { color: '#334155', fontSize: 12 },
      axisLine: { lineStyle: { color: '#cbd5e1' } },
    },
    series: [
      {
        type: 'bar',
        data: values.map((v) => ({
          value: v,
          itemStyle: {
            color: v >= 75 ? '#10b981' : v >= 55 ? '#f59e0b' : '#ef4444',
            borderRadius: [0, 6, 6, 0],
          },
        })),
        barMaxWidth: 22,
        label: {
          show: true,
          position: 'right',
          formatter: '{c}%',
          color: '#475569',
          fontSize: 11,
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

watch(() => props.items, render, { deep: true })

onBeforeUnmount(() => {
  window.removeEventListener('resize', handleResize)
  instance?.dispose()
})
</script>

<template>
  <div ref="chartRef" class="w-full h-64" />
</template>
