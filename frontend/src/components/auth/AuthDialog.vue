<script setup lang="ts">
import { ref } from 'vue'
import { ElMessage } from 'element-plus'
import { Lock, Message, User } from '@element-plus/icons-vue'
import { useAuthStore } from '@/stores/auth'

const auth = useAuthStore()

const activeTab = ref<'login' | 'register'>('login')
const submitting = ref(false)

const loginForm = ref({
  identifier: '',
  password: '',
})

const registerForm = ref({
  username: '',
  email: '',
  password: '',
})

function fillDemo() {
  activeTab.value = 'login'
  loginForm.value.identifier = 'demo'
  loginForm.value.password = 'demo123456'
}

async function handleLogin() {
  if (!loginForm.value.identifier.trim() || !loginForm.value.password) {
    ElMessage.warning('请填写账号和密码')
    return
  }
  submitting.value = true
  try {
    await auth.login(loginForm.value.identifier.trim(), loginForm.value.password)
    ElMessage.success('登录成功')
  } finally {
    submitting.value = false
  }
}

async function handleRegister() {
  if (!registerForm.value.username.trim() || !registerForm.value.password) {
    ElMessage.warning('请填写用户名和密码')
    return
  }
  submitting.value = true
  try {
    await auth.register(
      registerForm.value.username.trim(),
      registerForm.value.password,
      registerForm.value.email.trim() || undefined,
    )
    ElMessage.success('注册成功，已自动登录')
  } finally {
    submitting.value = false
  }
}
</script>

<template>
  <el-dialog
    v-model="auth.authDialogVisible"
    title="登录 YAET 账号"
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

    <el-tabs v-model="activeTab" stretch>
      <el-tab-pane label="账号登录" name="login">
        <el-form label-position="top" @submit.prevent="handleLogin">
          <el-form-item label="用户名或邮箱">
            <el-input
              v-model="loginForm.identifier"
              size="large"
              placeholder="请输入用户名或邮箱"
              :prefix-icon="User"
              clearable
            />
          </el-form-item>
          <el-form-item label="密码">
            <el-input
              v-model="loginForm.password"
              size="large"
              type="password"
              show-password
              placeholder="请输入密码"
              :prefix-icon="Lock"
            />
          </el-form-item>
          <el-form-item style="margin-bottom: 12px">
            <el-button
              type="primary"
              size="large"
              style="width: 100%"
              native-type="submit"
              :loading="submitting"
            >
              登录并继续
            </el-button>
          </el-form-item>
        </el-form>

        <el-card shadow="never" body-style="padding: 10px 14px">
          <div style="display: flex; align-items: center; justify-content: space-between; font-size: 12px">
            <el-text type="info" size="small">
              演示账号：<el-tag size="small" type="info" effect="plain">demo / demo123456</el-tag>
            </el-text>
            <el-button type="primary" link size="small" @click="fillDemo">一键填充</el-button>
          </div>
        </el-card>
      </el-tab-pane>

      <el-tab-pane label="注册新账号" name="register">
        <el-form label-position="top" @submit.prevent="handleRegister">
          <el-form-item label="用户名">
            <el-input
              v-model="registerForm.username"
              size="large"
              placeholder="2–32 位字符"
              :prefix-icon="User"
              clearable
            />
          </el-form-item>
          <el-form-item label="邮箱（可选）">
            <el-input
              v-model="registerForm.email"
              size="large"
              placeholder="用于找回或登录"
              :prefix-icon="Message"
              clearable
            />
          </el-form-item>
          <el-form-item label="密码">
            <el-input
              v-model="registerForm.password"
              size="large"
              type="password"
              show-password
              placeholder="至少 6 位"
              :prefix-icon="Lock"
            />
          </el-form-item>
          <el-form-item style="margin-bottom: 0">
            <el-button
              type="primary"
              size="large"
              style="width: 100%"
              native-type="submit"
              :loading="submitting"
            >
              注册并继续
            </el-button>
          </el-form-item>
        </el-form>
      </el-tab-pane>
    </el-tabs>
  </el-dialog>
</template>
