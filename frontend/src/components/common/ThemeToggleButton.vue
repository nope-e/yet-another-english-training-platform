<script setup lang="ts">
import { Moon, Sunny } from '@element-plus/icons-vue'
import { useThemeStore } from '@/stores/theme'

const theme = useThemeStore()
</script>

<template>
  <el-tooltip :content="theme.isDark ? '切换为明亮模式' : '切换为深色模式'" placement="bottom">
    <el-button
      circle
      size="small"
      :icon="theme.isDark ? Sunny : Moon"
      @click="theme.toggleTheme()"
    />
  </el-tooltip>
</template>
