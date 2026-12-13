<script setup lang="ts">
import { ref } from 'vue'
import { useRoute, useRouter } from 'vue-router'
import { ElMessage } from 'element-plus'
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
    const redirect = (route.query.redirect as string) || '/dashboard'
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
    router.replace('/dashboard')
  } finally {
    submitting.value = false
  }
}
</script>

<template>
  <div class="min-h-screen flex bg-slate-50">
    <!-- Left Academic Banner -->
    <div
      class="hidden lg:flex lg:w-1/2 bg-gradient-to-br from-indigo-700 via-indigo-800 to-slate-900 text-white p-14 flex-col justify-between"
    >
      <div class="flex items-center gap-3">
        <div class="w-10 h-10 rounded-xl bg-white/15 backdrop-blur flex items-center justify-center font-bold text-lg">
          CE
        </div>
        <span class="font-semibold tracking-wide text-indigo-100">YAET · CET Practice Platform</span>
      </div>

      <div class="max-w-lg space-y-6">
        <h1 class="text-4xl font-bold leading-tight tracking-tight">
          四六级历年真题<br />整卷 · 分题 · 自主组卷精练
        </h1>
        <p class="text-indigo-200 leading-relaxed text-base">
          内置 2015–2026 年 152 套四六级真题与原声分段听力，支持逐段精听跳转、AB 复读、710
          分制动态估分、自动错题本与薄弱项追踪。
        </p>
        <div class="grid grid-cols-3 gap-4 pt-4">
          <div class="bg-white/10 rounded-xl p-4 backdrop-blur-sm">
            <div class="text-2xl font-bold">152</div>
            <div class="text-xs text-indigo-200 mt-1">历年完整套卷</div>
          </div>
          <div class="bg-white/10 rounded-xl p-4 backdrop-blur-sm">
            <div class="text-2xl font-bold">1,598</div>
            <div class="text-xs text-indigo-200 mt-1">去重独立题组</div>
          </div>
          <div class="bg-white/10 rounded-xl p-4 backdrop-blur-sm">
            <div class="text-2xl font-bold">3 模式</div>
            <div class="text-xs text-indigo-200 mt-1">整卷/分题/组卷</div>
          </div>
        </div>
      </div>

      <div class="text-xs text-indigo-300/80">
        Vue 3 + Pinia + Element Plus + Tailwind CSS · Rust Actix-web + SeaORM + PostgreSQL
      </div>
    </div>

    <!-- Right Auth Card -->
    <div class="flex-1 flex items-center justify-center p-6">
      <div class="w-full max-w-md bg-white rounded-2xl shadow-sm border border-slate-200 p-8">
        <div class="mb-6">
          <h2 class="text-2xl font-bold text-slate-900">欢迎使用 YAET</h2>
          <p class="text-sm text-slate-500 mt-1">登录账号同步你的做题进度、错题本与估分曲线</p>
        </div>

        <el-tabs v-model="activeTab" stretch>
          <el-tab-pane label="登录" name="login">
            <el-form class="mt-4 space-y-4" @submit.prevent="handleLogin">
              <el-form-item>
                <el-input
                  v-model="loginForm.identifier"
                  size="large"
                  placeholder="用户名或邮箱"
                  clearable
                />
              </el-form-item>
              <el-form-item>
                <el-input
                  v-model="loginForm.password"
                  size="large"
                  type="password"
                  show-password
                  placeholder="密码"
                />
              </el-form-item>
              <el-button
                type="primary"
                size="large"
                class="w-full"
                native-type="submit"
                :loading="submitting"
              >
                立即登录
              </el-button>
            </el-form>

            <div class="mt-4 flex items-center justify-between text-xs text-slate-500 bg-slate-50 rounded-lg px-3 py-2.5">
              <span>演示账号：<code class="font-mono text-slate-700">demo / demo123456</code></span>
              <el-button type="primary" link size="small" @click="fillDemo">一键填充</el-button>
            </div>
          </el-tab-pane>

          <el-tab-pane label="注册新账号" name="register">
            <el-form class="mt-4 space-y-4" @submit.prevent="handleRegister">
              <el-form-item>
                <el-input
                  v-model="registerForm.username"
                  size="large"
                  placeholder="用户名（2–32 位）"
                  clearable
                />
              </el-form-item>
              <el-form-item>
                <el-input
                  v-model="registerForm.email"
                  size="large"
                  placeholder="邮箱（可选）"
                  clearable
                />
              </el-form-item>
              <el-form-item>
                <el-input
                  v-model="registerForm.password"
                  size="large"
                  type="password"
                  show-password
                  placeholder="密码（至少 6 位）"
                />
              </el-form-item>
              <el-button
                type="primary"
                size="large"
                class="w-full"
                native-type="submit"
                :loading="submitting"
              >
                注册并进入平台
              </el-button>
            </el-form>
          </el-tab-pane>
        </el-tabs>
      </div>
    </div>
  </div>
</template>
