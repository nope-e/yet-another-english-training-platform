<script setup lang="ts">
import { computed } from 'vue'
import { useRoute, useRouter } from 'vue-router'
import { Back, Key, SwitchButton, User } from '@element-plus/icons-vue'
import { useAuthStore } from '@/stores/auth'
import ThemeToggleButton from '@/components/common/ThemeToggleButton.vue'

const route = useRoute()
const router = useRouter()
const auth = useAuthStore()

const navItems = [
  { path: '/admin/users', label: '用户管理', icon: User },
  { path: '/admin/oidc', label: 'OIDC 配置', icon: Key },
]

const activeMenu = computed(() => {
  const found = navItems.find((item) => route.path.startsWith(item.path))
  return found ? found.path : '/admin/users'
})

function handleSelect(index: string) {
  router.push(index)
}

function handleLogout() {
  auth.adminLogout()
  router.replace('/admin/login')
}
</script>

<template>
  <el-container class="admin-shell">
    <el-aside width="236px" class="admin-aside">
      <div class="admin-brand" @click="router.push('/admin/users')">
        <img src="/favicon.svg" alt="YAET" class="brand-logo" />
        <div class="brand-meta">
          <div class="brand-title">YAET 管理后台</div>
          <el-text type="info" size="small">OIDC & 用户管理</el-text>
        </div>
        <div @click.stop>
          <ThemeToggleButton />
        </div>
      </div>

      <el-menu :default-active="activeMenu" class="admin-menu" @select="handleSelect">
        <el-menu-item v-for="item in navItems" :key="item.path" :index="item.path">
          <el-icon><component :is="item.icon" /></el-icon>
          <span>{{ item.label }}</span>
        </el-menu-item>
      </el-menu>

      <div class="admin-aside-footer">
        <div class="admin-identity">
          <el-tag
            :type="auth.adminMe?.is_bootstrap_admin ? 'warning' : 'success'"
            size="small"
            effect="light"
          >
            {{ auth.adminMe?.is_bootstrap_admin ? '超级管理员' : 'OIDC 管理员' }}
          </el-tag>
          <el-text size="small" truncated style="font-weight: 600">
            {{ auth.adminMe?.username || 'admin' }}
          </el-text>
        </div>

        <el-space direction="vertical" fill :size="8" style="width: 100%; margin-top: 10px">
          <el-button plain size="small" :icon="Back" @click="router.push('/papers')">
            返回刷题平台
          </el-button>
          <el-button type="danger" plain size="small" :icon="SwitchButton" @click="handleLogout">
            退出管理后台
          </el-button>
        </el-space>
      </div>
    </el-aside>

    <el-container direction="vertical" class="admin-main-wrap">
      <el-main class="admin-main">
        <div class="admin-content">
          <RouterView />
        </div>
      </el-main>
    </el-container>
  </el-container>
</template>

<style scoped>
.admin-shell {
  min-height: 100vh;
  background-color: var(--el-bg-color-page);
}

.admin-aside {
  background-color: var(--el-bg-color);
  border-right: 1px solid var(--el-border-color-lighter);
  display: flex;
  flex-direction: column;
  position: sticky;
  top: 0;
  height: 100vh;
  flex-shrink: 0;
}

.admin-brand {
  height: 60px;
  padding: 0 16px;
  display: flex;
  align-items: center;
  gap: 10px;
  border-bottom: 1px solid var(--el-border-color-lighter);
  cursor: pointer;
}

.brand-logo {
  width: 34px;
  height: 34px;
  border-radius: 8px;
  flex-shrink: 0;
}

.brand-meta {
  flex: 1;
  min-width: 0;
  line-height: 1.25;
}

.brand-title {
  font-size: 15px;
  font-weight: 700;
  color: var(--el-text-color-primary);
}

.admin-menu {
  flex: 1;
  border-right: none;
  padding: 10px 8px;
}

.admin-menu :deep(.el-menu-item) {
  border-radius: 8px;
  margin-bottom: 4px;
  height: 44px;
}

.admin-aside-footer {
  padding: 14px 12px;
  border-top: 1px solid var(--el-border-color-lighter);
}

.admin-identity {
  display: flex;
  align-items: center;
  gap: 8px;
}

.admin-main-wrap {
  min-width: 0;
  flex: 1;
}

.admin-main {
  padding: 24px;
}

.admin-content {
  max-width: 1280px;
  margin: 0 auto;
}
</style>
