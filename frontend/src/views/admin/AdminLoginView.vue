<script setup lang="ts">
import { onMounted, ref } from 'vue'
import { useRoute, useRouter } from 'vue-router'
import { ElMessage } from 'element-plus'
import { Back, Key, Lock } from '@element-plus/icons-vue'
import { adminApi } from '@/api'
import { useAuthStore } from '@/stores/auth'
import type { AdminAuthStatus } from '@/types'

const router = useRouter()
const route = useRoute()
const auth = useAuthStore()

const status = ref<AdminAuthStatus | null>(null)
const loadingStatus = ref(true)
const password = ref('')
const submitting = ref(false)
const oidcRedirecting = ref(false)

onMounted(async () => {
  try {
    const existing = await auth.fetchAdminMe()
    if (existing?.is_admin) {
      const redirect = (route.query.redirect as string) || '/admin/users'
      router.replace(redirect)
      return
    }
    status.value = await adminApi.authStatus()
  } finally {
    loadingStatus.value = false
  }
})

async function handlePasswordLogin() {
  if (!password.value) {
    ElMessage.warning('请输入管理员密码')
    return
  }
  submitting.value = true
  try {
    await auth.adminLoginWithPassword(password.value)
    ElMessage.success('已进入管理后台')
    const redirect = (route.query.redirect as string) || '/admin/users'
    router.replace(redirect)
  } finally {
    submitting.value = false
  }
}

async function handleOidcAdminLogin() {
  oidcRedirecting.value = true
  try {
    const redirect = (route.query.redirect as string) || '/admin/users'
    await auth.startOidcLogin(redirect)
  } catch {
    oidcRedirecting.value = false
  }
}
</script>

<template>
  <el-container class="admin-login-shell">
    <el-main class="admin-login-main">
      <el-card shadow="always" class="admin-login-card" v-loading="loadingStatus">
        <template #header>
          <el-space :size="10">
            <img
              src="/favicon.svg"
              alt="YAET"
              style="width: 36px; height: 36px; border-radius: 8px; display: block"
            />
            <div>
              <div class="card-title">YAET 管理后台登录</div>
              <el-text size="small" type="info">配置 OIDC 单点登录与管理平台用户</el-text>
            </div>
          </el-space>
        </template>

        <template v-if="status?.password_login_enabled">
          <el-form label-position="top" @submit.prevent="handlePasswordLogin">
            <el-form-item label="管理员密码 (ADMIN_PASSWORD)">
              <el-input
                v-model="password"
                type="password"
                size="large"
                show-password
                placeholder="请输入后端环境变量配置的管理员密码"
                :prefix-icon="Lock"
              />
            </el-form-item>
            <el-form-item style="margin-bottom: 12px">
              <el-button
                type="primary"
                size="large"
                native-type="submit"
                :loading="submitting"
                style="width: 100%"
              >
                登录管理后台
              </el-button>
            </el-form-item>
          </el-form>
        </template>

        <template v-else-if="!loadingStatus && status?.password_login_locked_by_admin">
          <el-alert
            title="已禁用管理员密码登录"
            description="系统已存在管理员账号，根据安全策略已自动关闭密码登录入口，请使用 OIDC 管理员账号登录。"
            type="info"
            :closable="false"
            show-icon
            style="margin-bottom: 14px"
          />
        </template>

        <template v-else-if="!loadingStatus && !status?.oidc_enabled">
          <el-alert
            title="未配置管理员登录方式"
            description="请在后端 .env 中设置 ADMIN_PASSWORD 后重启服务，以便首次进入后台配置 OIDC。"
            type="warning"
            :closable="false"
            show-icon
            style="margin-bottom: 14px"
          />
        </template>

        <template v-if="status?.oidc_enabled">
          <el-divider v-if="status?.password_login_enabled">或</el-divider>
          <el-button
            :type="status?.password_login_enabled ? 'default' : 'primary'"
            size="large"
            :icon="Key"
            :loading="oidcRedirecting"
            style="width: 100%"
            @click="handleOidcAdminLogin"
          >
            使用 {{ status.provider_name }} 管理员账号登录
          </el-button>
        </template>

        <el-divider />

        <el-button plain :icon="Back" style="width: 100%" @click="router.push('/papers')">
          返回刷题平台
        </el-button>
      </el-card>
    </el-main>
  </el-container>
</template>

<style scoped>
.admin-login-shell {
  min-height: 100vh;
  background-color: var(--el-bg-color-page);
}

.admin-login-main {
  display: flex;
  align-items: center;
  justify-content: center;
  padding: 24px;
}

.admin-login-card {
  width: 100%;
  max-width: 460px;
}

.card-title {
  font-size: 16px;
  font-weight: 700;
  color: var(--el-text-color-primary);
}
</style>
