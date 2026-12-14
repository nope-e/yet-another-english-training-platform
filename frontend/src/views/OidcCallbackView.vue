<script setup lang="ts">
import { onMounted, ref } from 'vue'
import { useRoute, useRouter } from 'vue-router'
import { ElMessage } from 'element-plus'
import { useAuthStore } from '@/stores/auth'

const route = useRoute()
const router = useRouter()
const auth = useAuthStore()

const errorMessage = ref<string | null>(null)
const processing = ref(true)

onMounted(async () => {
  const errorParam = route.query.error as string | undefined
  const errorDesc = route.query.error_description as string | undefined
  if (errorParam) {
    errorMessage.value = errorDesc || `OIDC 认证被拒绝或失败 (${errorParam})`
    processing.value = false
    return
  }

  const code = (route.query.code as string) || ''
  const state = (route.query.state as string) || ''
  if (!code || !state) {
    errorMessage.value = '缺少 OIDC 回调参数 (code / state)，请重新发起登录。'
    processing.value = false
    return
  }

  try {
    const res = await auth.completeOidcCallback(code, state)
    ElMessage.success(`欢迎回来，${res.user.display_name || res.user.username}`)
    const target = res.return_to && res.return_to.startsWith('/') ? res.return_to : '/papers'
    router.replace(target)
  } catch (err: any) {
    errorMessage.value =
      err?.response?.data?.message || err?.message || 'OIDC 登录回调验证失败，请重试。'
    processing.value = false
  }
})
</script>

<template>
  <el-container class="callback-shell">
    <el-main class="callback-main">
      <el-card shadow="always" class="callback-card">
        <template v-if="processing">
          <div class="callback-loading">
            <el-skeleton :rows="3" animated />
            <el-text type="info" style="display: block; margin-top: 16px; text-align: center">
              正在验证 OIDC 身份令牌，请稍候...
            </el-text>
          </div>
        </template>

        <template v-else>
          <el-result icon="error" title="OIDC 登录失败" :sub-title="errorMessage || '请稍后重试'">
            <template #extra>
              <el-space>
                <el-button type="primary" @click="router.replace('/login')">重新登录</el-button>
                <el-button @click="router.replace('/papers')">返回试卷库</el-button>
              </el-space>
            </template>
          </el-result>
        </template>
      </el-card>
    </el-main>
  </el-container>
</template>

<style scoped>
.callback-shell {
  min-height: 100vh;
  background-color: var(--el-bg-color-page);
}

.callback-main {
  display: flex;
  align-items: center;
  justify-content: center;
  padding: 24px;
}

.callback-card {
  width: 100%;
  max-width: 480px;
}

.callback-loading {
  padding: 16px 8px;
}
</style>
