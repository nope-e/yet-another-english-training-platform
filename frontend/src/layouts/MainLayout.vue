<script setup lang="ts">
import { computed, ref, watch } from 'vue'
import { useRoute, useRouter } from 'vue-router'
import { useWindowSize } from '@vueuse/core'
import {
  Collection,
  DataAnalysis,
  Document,
  Expand,
  Fold,
  MagicStick,
  Notebook,
  SwitchButton,
  User,
} from '@element-plus/icons-vue'
import { useAuthStore } from '@/stores/auth'
import { useBuilderStore } from '@/stores/builder'
import ThemeToggleButton from '@/components/common/ThemeToggleButton.vue'

const route = useRoute()
const router = useRouter()
const auth = useAuthStore()
const builder = useBuilderStore()

const { width: windowWidth } = useWindowSize()
const isMobile = computed(() => windowWidth.value < 768)
const isTablet = computed(() => windowWidth.value >= 768 && windowWidth.value < 1024)

const isCollapsed = ref(windowWidth.value < 1024)
const mobileDrawerOpen = ref(false)

watch(isTablet, (tablet) => {
  isCollapsed.value = tablet
})

watch(isMobile, (mobile) => {
  if (!mobile) {
    mobileDrawerOpen.value = false
    isCollapsed.value = windowWidth.value < 1024
  }
})

watch(
  () => route.path,
  () => {
    mobileDrawerOpen.value = false
  },
)

const navItems = [
  { path: '/papers', label: '整卷真题库', icon: Document },
  { path: '/drill', label: '分题专项库', icon: Collection },
  { path: '/builder', label: '自主组卷', icon: MagicStick, badge: true },
  { path: '/dashboard', label: '学习看板', icon: DataAnalysis, authHint: true },
  { path: '/review', label: '错题与收藏', icon: Notebook, authHint: true },
]

const activeMenu = computed(() => {
  const found = navItems.find((item) => route.path.startsWith(item.path))
  return found ? found.path : '/papers'
})

function handleSelect(index: string) {
  router.push(index)
  mobileDrawerOpen.value = false
}

function toggleCollapse() {
  isCollapsed.value = !isCollapsed.value
}

function handleLogout() {
  auth.logout()
  mobileDrawerOpen.value = false
  if (route.meta.requiresAuth) {
    router.push('/papers')
  }
}

function openAuthDialog() {
  mobileDrawerOpen.value = false
  auth.openAuthDialog('登录账号即可解锁在线做题、交卷评分与错题复盘。')
}
</script>

<template>
  <el-container class="app-shell" :direction="isMobile ? 'vertical' : 'horizontal'">
    <!-- Mobile Top Header (< 768px) -->
    <el-header v-if="isMobile" height="56px" class="mobile-header no-print">
      <div class="mobile-header-left">
        <el-button
          text
          circle
          :icon="Expand"
          aria-label="打开导航菜单"
          @click="mobileDrawerOpen = true"
        />
        <div class="mobile-brand" @click="router.push('/papers')">
          <img src="/favicon.svg" alt="YAET" class="brand-logo brand-logo--sm" />
          <span class="brand-title">YAET Platform</span>
        </div>
      </div>

      <div class="mobile-header-right">
        <ThemeToggleButton />
        <el-button
          v-if="auth.isAuthenticated"
          size="small"
          text
          :icon="User"
          @click="mobileDrawerOpen = true"
        >
          {{ auth.user?.username || '学习者' }}
        </el-button>
        <el-button v-else type="primary" size="small" @click="openAuthDialog">
          登录
        </el-button>
      </div>
    </el-header>

    <!-- Desktop / Tablet Collapsible Left Aside (>= 768px) -->
    <el-aside
      v-else
      :width="isCollapsed ? '64px' : '236px'"
      class="app-aside no-print"
      :class="{ 'is-collapsed': isCollapsed }"
    >
      <div class="brand-header" @click="router.push('/papers')">
        <el-tooltip
          :disabled="!isCollapsed"
          content="YAET Platform · CET-4 / CET-6 真题"
          placement="right"
        >
          <img src="/favicon.svg" alt="YAET" class="brand-logo" />
        </el-tooltip>
        <template v-if="!isCollapsed">
          <div class="brand-meta">
            <div class="brand-title">YAET Platform</div>
            <el-text type="info" size="small">CET-4 / CET-6 真题</el-text>
          </div>
          <div class="brand-theme-btn" @click.stop>
            <ThemeToggleButton />
          </div>
        </template>
      </div>

      <el-scrollbar class="aside-scroll">
        <el-menu
          :default-active="activeMenu"
          :collapse="isCollapsed"
          :collapse-transition="false"
          class="aside-menu"
          @select="handleSelect"
        >
          <el-menu-item v-for="item in navItems" :key="item.path" :index="item.path">
            <el-badge
              v-if="isCollapsed && item.badge && builder.selectedGroups.length > 0"
              :value="builder.selectedGroups.length"
              type="primary"
              class="collapsed-icon-badge"
            >
              <el-icon><component :is="item.icon" /></el-icon>
            </el-badge>
            <el-icon v-else><component :is="item.icon" /></el-icon>

            <template #title>
              <span class="menu-title-wrap">
                <span class="menu-label">{{ item.label }}</span>
                <el-badge
                  v-if="item.badge && builder.selectedGroups.length > 0"
                  :value="builder.selectedGroups.length"
                  type="primary"
                  class="menu-badge"
                />
                <el-tag
                  v-else-if="item.authHint && !auth.isAuthenticated"
                  size="small"
                  type="info"
                  effect="plain"
                  class="menu-tag"
                >
                  登录
                </el-tag>
              </span>
            </template>
          </el-menu-item>
        </el-menu>
      </el-scrollbar>

      <div class="aside-collapse-bar">
        <template v-if="isCollapsed">
          <ThemeToggleButton />
          <el-tooltip content="展开菜单" placement="right">
            <el-button
              circle
              text
              :icon="Expand"
              aria-label="展开菜单"
              @click="toggleCollapse"
            />
          </el-tooltip>
        </template>
        <el-button
          v-else
          text
          class="collapse-toggle-btn"
          :icon="Fold"
          @click="toggleCollapse"
        >
          收起侧边栏
        </el-button>
      </div>

      <div class="aside-footer">
        <template v-if="isCollapsed">
          <div class="collapsed-footer">
            <template v-if="auth.isAuthenticated">
              <el-tooltip
                :content="`${auth.user?.username || '学习者'}（点击退出登录）`"
                placement="right"
              >
                <el-button circle text @click="handleLogout">
                  <el-avatar :size="30" :icon="User" class="user-avatar" />
                </el-button>
              </el-tooltip>
            </template>
            <template v-else>
              <el-tooltip content="登录 / 注册" placement="right">
                <el-button
                  type="primary"
                  circle
                  :icon="User"
                  aria-label="登录或注册"
                  @click="openAuthDialog"
                />
              </el-tooltip>
            </template>
          </div>
        </template>

        <template v-else-if="auth.isAuthenticated">
          <div class="user-card">
            <el-avatar :size="34" :icon="User" class="user-avatar" />
            <div class="user-info">
              <div class="user-name">{{ auth.user?.username || '学习者' }}</div>
              <el-text type="info" size="small" truncated>
                {{ auth.user?.email || 'CET 备考中' }}
              </el-text>
            </div>
            <el-tooltip content="退出登录" placement="top">
              <el-button circle text :icon="SwitchButton" @click="handleLogout" />
            </el-tooltip>
          </div>
        </template>

        <template v-else>
          <el-card shadow="never" body-style="padding: 12px">
            <div class="guest-box">
              <div class="guest-title">
                <el-tag size="small" type="success" effect="light">游客模式</el-tag>
                <el-text size="small" type="info">可免费浏览试卷</el-text>
              </div>
              <el-text size="small" type="info" class="guest-desc">
                登录后可在线作答、710 分制自动评分并沉淀错题本
              </el-text>
              <el-button
                type="primary"
                size="small"
                style="width: 100%; margin-top: 8px"
                @click="openAuthDialog"
              >
                登录 / 注册
              </el-button>
            </div>
          </el-card>
        </template>
      </div>
    </el-aside>

    <!-- Mobile Navigation Drawer -->
    <el-drawer
      v-model="mobileDrawerOpen"
      direction="ltr"
      size="260px"
      :with-header="false"
      class="mobile-nav-drawer no-print"
      style="--el-drawer-padding-primary: 0"
    >
      <div class="drawer-shell">
        <div class="brand-header" @click="handleSelect('/papers')">
          <img src="/favicon.svg" alt="YAET" class="brand-logo" />
          <div class="brand-meta">
            <div class="brand-title">YAET Platform</div>
            <el-text type="info" size="small">CET-4 / CET-6 真题</el-text>
          </div>
          <div class="brand-theme-btn" @click.stop>
            <ThemeToggleButton />
          </div>
        </div>

        <el-scrollbar class="aside-scroll">
          <el-menu
            :default-active="activeMenu"
            class="aside-menu"
            @select="handleSelect"
          >
            <el-menu-item v-for="item in navItems" :key="item.path" :index="item.path">
              <el-icon><component :is="item.icon" /></el-icon>
              <template #title>
                <span class="menu-title-wrap">
                  <span class="menu-label">{{ item.label }}</span>
                  <el-badge
                    v-if="item.badge && builder.selectedGroups.length > 0"
                    :value="builder.selectedGroups.length"
                    type="primary"
                    class="menu-badge"
                  />
                  <el-tag
                    v-else-if="item.authHint && !auth.isAuthenticated"
                    size="small"
                    type="info"
                    effect="plain"
                    class="menu-tag"
                  >
                    登录
                  </el-tag>
                </span>
              </template>
            </el-menu-item>
          </el-menu>
        </el-scrollbar>

        <div class="aside-footer">
          <template v-if="auth.isAuthenticated">
            <div class="user-card">
              <el-avatar :size="34" :icon="User" class="user-avatar" />
              <div class="user-info">
                <div class="user-name">{{ auth.user?.username || '学习者' }}</div>
                <el-text type="info" size="small" truncated>
                  {{ auth.user?.email || 'CET 备考中' }}
                </el-text>
              </div>
              <el-tooltip content="退出登录" placement="top">
                <el-button circle text :icon="SwitchButton" @click="handleLogout" />
              </el-tooltip>
            </div>
          </template>
          <template v-else>
            <el-card shadow="never" body-style="padding: 12px">
              <div class="guest-box">
                <div class="guest-title">
                  <el-tag size="small" type="success" effect="light">游客模式</el-tag>
                  <el-text size="small" type="info">可免费浏览试卷</el-text>
                </div>
                <el-text size="small" type="info" class="guest-desc">
                  登录后可在线作答、710 分制自动评分并沉淀错题本
                </el-text>
                <el-button
                  type="primary"
                  size="small"
                  style="width: 100%; margin-top: 8px"
                  @click="openAuthDialog"
                >
                  登录 / 注册
                </el-button>
              </div>
            </el-card>
          </template>
        </div>
      </div>
    </el-drawer>

    <!-- Main Viewport -->
    <el-container direction="vertical" class="app-main-wrap">
      <el-main class="app-main">
        <div class="app-content">
          <RouterView />
        </div>
      </el-main>
    </el-container>
  </el-container>
</template>

<style scoped>
.app-shell {
  min-height: 100vh;
  background-color: var(--el-bg-color-page);
}

.mobile-header {
  position: sticky;
  top: 0;
  z-index: 30;
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 8px;
  padding: 0 12px;
  background-color: var(--el-bg-color);
  border-bottom: 1px solid var(--el-border-color-lighter);
}

.mobile-header-left,
.mobile-header-right {
  display: flex;
  align-items: center;
  gap: 8px;
  min-width: 0;
}

.mobile-brand {
  display: flex;
  align-items: center;
  gap: 8px;
  cursor: pointer;
  min-width: 0;
}

.app-aside {
  background-color: var(--el-bg-color);
  border-right: 1px solid var(--el-border-color-lighter);
  display: flex;
  flex-direction: column;
  position: sticky;
  top: 0;
  height: 100vh;
  transition: width 0.2s ease;
  overflow: hidden;
  flex-shrink: 0;
}

.brand-header {
  height: 56px;
  padding: 0 16px;
  display: flex;
  align-items: center;
  gap: 10px;
  border-bottom: 1px solid var(--el-border-color-lighter);
  cursor: pointer;
  flex-shrink: 0;
}

.app-aside.is-collapsed .brand-header {
  padding: 0;
  justify-content: center;
}

.brand-logo {
  width: 36px;
  height: 36px;
  border-radius: 8px;
  flex-shrink: 0;
  display: block;
}

.brand-logo--sm {
  width: 28px;
  height: 28px;
}

.brand-meta {
  display: flex;
  flex-direction: column;
  line-height: 1.2;
  flex: 1;
  min-width: 0;
}

.brand-theme-btn {
  flex-shrink: 0;
}

.brand-title {
  font-weight: 700;
  font-size: 15px;
  color: var(--el-text-color-primary);
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
}

.aside-scroll {
  flex: 1;
}

.aside-menu {
  border-right: none;
  padding: 8px;
}

.app-aside.is-collapsed .aside-menu {
  padding: 8px 6px;
  width: 100%;
}

.aside-menu :deep(.el-menu-item) {
  border-radius: 8px;
  margin-bottom: 4px;
  height: 44px;
}

.app-aside.is-collapsed .aside-menu :deep(.el-menu-item) {
  padding: 0 !important;
  justify-content: center;
}

.app-aside.is-collapsed .aside-menu :deep(.el-menu-tooltip__trigger) {
  padding: 0 !important;
  justify-content: center;
}

.collapsed-icon-badge {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  line-height: 1;
}

.menu-title-wrap {
  display: inline-flex;
  align-items: center;
  gap: 8px;
  flex: 1;
  min-width: 0;
}

.menu-label {
  flex: 1;
  overflow: hidden;
  text-overflow: ellipsis;
}

.menu-badge,
.menu-tag {
  margin-left: auto;
  flex-shrink: 0;
}

.aside-collapse-bar {
  padding: 8px 12px;
  border-top: 1px solid var(--el-border-color-lighter);
  display: flex;
  align-items: center;
  justify-content: center;
  gap: 8px;
  flex-shrink: 0;
}

.app-aside.is-collapsed .aside-collapse-bar {
  flex-direction: column;
  padding: 10px 6px;
}

.app-aside.is-collapsed .aside-collapse-bar :deep(.el-button),
.collapsed-footer :deep(.el-button) {
  margin-left: 0;
}

.collapse-toggle-btn {
  width: 100%;
  justify-content: flex-start;
  color: var(--el-text-color-secondary);
}

.aside-footer {
  padding: 12px;
  border-top: 1px solid var(--el-border-color-lighter);
  flex-shrink: 0;
}

.app-aside.is-collapsed .aside-footer {
  padding: 10px 6px;
}

.collapsed-footer {
  display: flex;
  flex-direction: column;
  align-items: center;
  gap: 8px;
}

.drawer-shell {
  height: 100%;
  display: flex;
  flex-direction: column;
}

:deep(.mobile-nav-drawer .el-drawer__body) {
  padding: 0;
}

.user-card {
  display: flex;
  align-items: center;
  gap: 10px;
}

.user-avatar {
  background-color: var(--el-color-primary-light-8);
  color: var(--el-color-primary);
  flex-shrink: 0;
}

.user-info {
  flex: 1;
  min-width: 0;
  display: flex;
  flex-direction: column;
}

.user-name {
  font-size: 13px;
  font-weight: 600;
  color: var(--el-text-color-primary);
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.guest-box {
  display: flex;
  flex-direction: column;
  gap: 6px;
}

.guest-title {
  display: flex;
  align-items: center;
  justify-content: space-between;
}

.guest-desc {
  line-height: 1.5;
}

.app-main-wrap {
  min-width: 0;
  flex: 1;
}

.app-main {
  padding: 24px;
}

.app-content {
  max-width: 1280px;
  margin: 0 auto;
}

@media (max-width: 1023px) {
  .app-main {
    padding: 18px;
  }
}

@media (max-width: 767px) {
  .app-main {
    padding: 14px 12px 24px;
  }
}
</style>
