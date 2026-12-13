<script setup lang="ts">
import { Printer } from '@element-plus/icons-vue'
import type { CetPrintOptions } from '@/utils/cetPaper'

const visible = defineModel<boolean>('visible', { required: true })
const options = defineModel<CetPrintOptions>('options', { required: true })

defineProps<{
  paperTitle: string
  isReport?: boolean
  isPractice?: boolean
}>()

const emit = defineEmits<{
  (e: 'confirm'): void
}>()
</script>

<template>
  <el-dialog
    v-model="visible"
    title="导出 CET 试卷 PDF"
    width="460px"
    align-center
    class="no-print"
  >
    <el-space direction="vertical" fill :size="14" style="width: 100%">
      <el-alert
        type="info"
        :closable="false"
        show-icon
        title="矢量高清 PDF 导出"
        description="点击下方导出后将打开系统打印预览，目标打印机选择「另存为 PDF」即可保存文字清晰可选中的 A4 仿 CET 真题卷 PDF。"
      />

      <el-descriptions :column="1" border size="small">
        <el-descriptions-item label="默认文件名">
          {{ paperTitle }}.pdf
        </el-descriptions-item>
        <el-descriptions-item label="纸张规格">
          A4 纵向 · 仿 CET 官方衬线排版
        </el-descriptions-item>
      </el-descriptions>

      <el-form label-position="left" label-width="180px">
        <el-form-item label="写作/翻译附带答题横线">
          <el-switch v-model="options.includeAnswerLines" />
        </el-form-item>

        <el-form-item label="听力部分打印题干文本">
          <el-switch v-model="options.includeListeningStems" />
        </el-form-item>

        <el-form-item label="按四大板块（Part I–IV）分页">
          <el-switch v-model="options.pageBreakByPart" />
        </el-form-item>

        <el-form-item v-if="isPractice" label="导出当前作答进度">
          <el-switch v-model="options.includePracticeProgress" />
        </el-form-item>

        <el-form-item v-if="isReport" label="导出作答记录与参考答案">
          <el-switch v-model="options.includeAnswersInReport" />
        </el-form-item>
      </el-form>
    </el-space>

    <template #footer>
      <el-button @click="visible = false">取消</el-button>
      <el-button type="primary" :icon="Printer" @click="emit('confirm')">
        立即生成并导出 PDF
      </el-button>
    </template>
  </el-dialog>
</template>
