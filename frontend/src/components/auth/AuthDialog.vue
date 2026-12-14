<script setup lang="ts">
import { ref } from 'vue'
import { useRouter } from 'vue-router'
import { Key, Setting } from '@element-plus/icons-vue'
import { useAuthStore } from '@/stores/auth'

const router = useRouter()
const auth = useAuthStore()

const redirecting = ref(false)

async function handleOidcLogin() {
  redirecting.value = true
  try {
    await auth.startOidcLogin()
  } catch {
    redirecting.value = false
  }
}

function goToAdmin() {
  auth.closeAuthDialog()
  router.push('/admin')
}
</script>

<template>
  <el-dialog
    v-model="auth.authDialogVisible"
    title="OIDC 统一登录"
    width="440px"
    align-center
    destroy-on-close
    class="no-print"
    @close="auth.closeAuthDialog()"
  >
    <el-alert
      v-if="auth.authDialogReason"
      :title="auth.authDialogReason"
      type="info"
      :closable="false"
      show-icon
      style="margin-bottom: 16px"
    />

    <div v-loading="auth.oidcLoading" style="min-height: 76px">
      <template v-if="auth.oidcStatus?.enabled">
        <el-button
          type="primary"
          size="large"
          :icon="Key"
          :loading="redirecting"
          style="width: 100%"
          @click="handleOidcLogin"
        >
          使用 {{ auth.oidcStatus.provider_name }} 登录并继续
        </el-button>
        <div style="margin-top: 12px; text-align: center">
          <el-text size="small" type="info">
            将跳转至统一身份认证页面，登录完成后自动返回当前页面
          </el-text>
        </div>
      </template>

      <template v-else-if="!auth.oidcLoading">
        <el-alert
          title="OIDC 登录尚未配置或未启用"
          description="请联系管理员在后台完成 OIDC 配置。"
          type="warning"
          :closable="false"
          show-icon
          style="margin-bottom: 14px"
        />
        <!-- <el-button plain :icon="Setting" style="width: 100%" @click="goToAdmin">
          前往管理后台
        </el-button> -->
      </template>
    </div>
  </el-dialog>
</template>
