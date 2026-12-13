<script setup lang="ts">
import { ref } from 'vue'
import { useRoute, useRouter } from 'vue-router'
import { ElMessage } from 'element-plus'
import { Document, Lock, Message, User } from '@element-plus/icons-vue'
import { useAuthStore } from '@/stores/auth'

const router = useRouter()
const route = useRoute()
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
  if (!loginForm.value.identifier || !loginForm.value.password) {
    ElMessage.warning('请填写账号和密码')
    return
  }
  submitting.value = true
  try {
    await auth.login(loginForm.value.identifier, loginForm.value.password)
    ElMessage.success('登录成功，开始今日精练吧')
    const redirect = (route.query.redirect as string) || '/papers'
    router.replace(redirect)
  } finally {
    submitting.value = false
  }
}

async function handleRegister() {
  if (!registerForm.value.username || !registerForm.value.password) {
    ElMessage.warning('请填写用户名和密码')
    return
  }
  submitting.value = true
  try {
    await auth.register(
      registerForm.value.username,
      registerForm.value.password,
      registerForm.value.email || undefined,
    )
    ElMessage.success('注册成功，已自动登录')
    const redirect = (route.query.redirect as string) || '/papers'
    router.replace(redirect)
  } finally {
    submitting.value = false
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
              <el-avatar shape="square" :size="36" style="background: var(--el-color-primary); font-weight: 700">
                CE
              </el-avatar>
              <div>
                <div class="auth-title">YAET · CET-4 / CET-6 精练平台</div>
                <el-text size="small" type="info">登录后解锁在线作答、710 分制自动评分与错题沉淀</el-text>
              </div>
            </el-space>
          </div>
        </template>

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
              <el-form-item>
                <el-button
                  type="primary"
                  size="large"
                  style="width: 100%"
                  native-type="submit"
                  :loading="submitting"
                >
                  立即登录
                </el-button>
              </el-form-item>
            </el-form>

            <el-card shadow="never" body-style="padding: 10px 14px">
              <div style="display: flex; align-items: center; justify-content: space-between">
                <el-text size="small" type="info">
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
                  placeholder="用户名（2–32 位）"
                  :prefix-icon="User"
                  clearable
                />
              </el-form-item>
              <el-form-item label="邮箱（可选）">
                <el-input
                  v-model="registerForm.email"
                  size="large"
                  placeholder="邮箱（可选）"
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
                  placeholder="密码（至少 6 位）"
                  :prefix-icon="Lock"
                />
              </el-form-item>
              <el-form-item>
                <el-button
                  type="primary"
                  size="large"
                  style="width: 100%"
                  native-type="submit"
                  :loading="submitting"
                >
                  注册并进入平台
                </el-button>
              </el-form-item>
            </el-form>
          </el-tab-pane>
        </el-tabs>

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
</style>
