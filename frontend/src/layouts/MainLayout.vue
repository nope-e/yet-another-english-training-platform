<script setup lang="ts">
import { computed } from 'vue'
import { useRoute, useRouter } from 'vue-router'
import {
  DataAnalysis,
  Document,
  Collection,
  MagicStick,
  Notebook,
  SwitchButton,
} from '@element-plus/icons-vue'
import { useAuthStore } from '@/stores/auth'
import { useBuilderStore } from '@/stores/builder'

const route = useRoute()
const router = useRouter()
const auth = useAuthStore()
const builder = useBuilderStore()

const navItems = [
  { path: '/dashboard', label: '学习看板', icon: DataAnalysis },
  { path: '/papers', label: '整卷真题', icon: Document },
  { path: '/drill', label: '分题专项', icon: Collection },
  { path: '/builder', label: '自主组卷', icon: MagicStick, badge: true },
  { path: '/review', label: '错题与收藏', icon: Notebook },
]

const currentPath = computed(() => route.path)

function handleLogout() {
  auth.logout()
  router.push('/login')
}
</script>

<template>
  <div class="min-h-screen flex bg-slate-50">
    <!-- Sidebar -->
    <aside class="w-60 shrink-0 bg-white border-r border-slate-200 flex flex-col">
      <div class="h-16 px-5 flex items-center gap-3 border-b border-slate-100">
        <div
          class="w-9 h-9 rounded-xl bg-indigo-600 text-white font-bold flex items-center justify-center shadow-sm"
        >
          CE
        </div>
        <div>
          <div class="font-bold text-slate-900 leading-tight tracking-tight">YAET Platform</div>
          <div class="text-xs text-slate-400">CET-4 / CET-6 精练系统</div>
        </div>
      </div>

      <nav class="flex-1 p-3 space-y-1">
        <router-link
          v-for="item in navItems"
          :key="item.path"
          :to="item.path"
          class="flex items-center justify-between px-3.5 py-2.5 rounded-xl text-sm font-medium transition-colors"
          :class="
            currentPath.startsWith(item.path)
              ? 'bg-indigo-50 text-indigo-700'
              : 'text-slate-600 hover:bg-slate-100 hover:text-slate-900'
          "
        >
          <span class="flex items-center gap-3">
            <el-icon :size="18"><component :is="item.icon" /></el-icon>
            {{ item.label }}
          </span>
          <span
            v-if="item.badge && builder.selectedGroups.length > 0"
            class="px-2 py-0.5 text-xs font-semibold rounded-full bg-indigo-600 text-white"
          >
            {{ builder.selectedGroups.length }}
          </span>
        </router-link>
      </nav>

      <div class="p-4 border-t border-slate-100">
        <div class="flex items-center justify-between">
          <div class="min-w-0">
            <div class="text-sm font-semibold text-slate-800 truncate">
              {{ auth.user?.username || '学习者' }}
            </div>
            <div class="text-xs text-slate-400 truncate">
              {{ auth.user?.email || 'CET 备考中' }}
            </div>
          </div>
          <el-tooltip content="退出登录" placement="top">
            <el-button circle text @click="handleLogout">
              <el-icon><SwitchButton /></el-icon>
            </el-button>
          </el-tooltip>
        </div>
      </div>
    </aside>

    <!-- Main Content -->
    <main class="flex-1 min-w-0 overflow-y-auto">
      <div class="max-w-7xl mx-auto p-6 lg:p-8">
        <RouterView />
      </div>
    </main>
  </div>
</template>
