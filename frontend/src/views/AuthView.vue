<script setup lang="ts">
import { onMounted, ref } from 'vue'
import { useRoute, useRouter } from 'vue-router'
import { Document, Key, Setting } from '@element-plus/icons-vue'
import { useAuthStore } from '@/stores/auth'

const router = useRouter()
const route = useRoute()
const auth = useAuthStore()

const redirecting = ref(false)

onMounted(() => {
  void auth.fetchOidcStatus(true)
})

async function handleOidcLogin() {
  redirecting.value = true
  try {
    const redirect = (route.query.redirect as string) || '/papers'
    await auth.startOidcLogin(redirect)
  } catch {
    redirecting.value = false
  }
}
</script>

<template>
  <el-container class="auth-shell">
    <el-main class="auth-main">
      <el-card shadow="always" class="auth-card">
        <template #header>
          <div class="auth-header">
            <el-space :size="10">
              <img
                src="/favicon.svg"
                alt="YAET"
                style="width: 36px; height: 36px; border-radius: 8px; display: block"
              />
              <div>
                <div class="auth-title">YAET · CET-4 / CET-6 精练平台</div>
                <el-text size="small" type="info">
                  登录以在线作答、710 分制自动评分与错题沉淀
                </el-text>
              </div>
            </el-space>
          </div>
        </template>

        <div v-loading="auth.oidcLoading" class="oidc-body">
          <template v-if="auth.oidcStatus?.enabled">
            <el-alert
              title="本平台已接入统一身份认证，无需单独注册账号。"
              type="info"
              :closable="false"
              show-icon
              style="margin-bottom: 18px"
            />
            <el-button
              type="primary"
              size="large"
              :icon="Key"
              :loading="redirecting"
              style="width: 100%"
              @click="handleOidcLogin"
            >
              使用 {{ auth.oidcStatus.provider_name }} 登录
            </el-button>
          </template>

          <template v-else-if="!auth.oidcLoading">
            <el-alert
              title="OIDC 登录尚未配置或未启用"
              description="请管理员前往管理后台完成 OIDC 提供商配置后即可启用统一登录。"
              type="warning"
              :closable="false"
              show-icon
              style="margin-bottom: 16px"
            />
            <el-button
              type="primary"
              plain
              size="large"
              :icon="Setting"
              style="width: 100%"
              @click="router.push('/admin')"
            >
              前往管理后台配置 OIDC
            </el-button>
          </template>
        </div>

        <el-divider>或</el-divider>

        <el-button
          plain
          size="large"
          :icon="Document"
          style="width: 100%"
          @click="router.push('/papers')"
        >
          以游客身份直接浏览试卷与导出 PDF
        </el-button>
      </el-card>
    </el-main>
  </el-container>
</template>

<style scoped>
.auth-shell {
  min-height: 100vh;
  background-color: var(--el-bg-color-page);
}

.auth-main {
  display: flex;
  align-items: center;
  justify-content: center;
  padding: 24px;
}

.auth-card {
  width: 100%;
  max-width: 460px;
}

.auth-title {
  font-size: 16px;
  font-weight: 700;
  color: var(--el-text-color-primary);
}

.oidc-body {
  min-height: 88px;
}
</style>
