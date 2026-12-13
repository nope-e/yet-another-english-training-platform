import { defineStore } from 'pinia'
import { computed, ref } from 'vue'
import { authApi } from '@/api'
import { TOKEN_KEY } from '@/api/client'
import type { UserProfile } from '@/types'

export const useAuthStore = defineStore('auth', () => {
  const token = ref<string | null>(localStorage.getItem(TOKEN_KEY))
  const user = ref<UserProfile | null>(null)
  const initialized = ref(false)

  // Global Element Plus Login Dialog state for seamless guest -> authenticated upgrade
  const authDialogVisible = ref(false)
  const authDialogReason = ref('')
  let pendingAuthAction: (() => void | Promise<void>) | null = null

  const isAuthenticated = computed(() => Boolean(token.value))

  function setSession(newToken: string, profile: UserProfile) {
    token.value = newToken
    user.value = profile
    localStorage.setItem(TOKEN_KEY, newToken)
  }

  function openAuthDialog(reason = '', onSuccess?: () => void | Promise<void>) {
    authDialogReason.value = reason
    pendingAuthAction = onSuccess ?? null
    authDialogVisible.value = true
  }

  function closeAuthDialog() {
    authDialogVisible.value = false
    pendingAuthAction = null
  }

  async function requireAuth(action: () => void | Promise<void>, reason?: string) {
    if (isAuthenticated.value) {
      await action()
      return true
    }
    openAuthDialog(
      reason || '游客模式支持免费浏览与导出试卷，登录账号后即可在线作答、自动判分与同步错题本。',
      action,
    )
    return false
  }

  async function runPendingAction() {
    const fn = pendingAuthAction
    pendingAuthAction = null
    authDialogVisible.value = false
    if (fn) {
      await fn()
    }
  }

  async function login(identifier: string, password: string) {
    const res = await authApi.login(identifier, password)
    setSession(res.token, res.user)
    initialized.value = true
    await runPendingAction()
    return res
  }

  async function register(username: string, password: string, email?: string) {
    const res = await authApi.register({ username, password, email })
    setSession(res.token, res.user)
    initialized.value = true
    await runPendingAction()
    return res
  }

  async function fetchMe() {
    if (!token.value) {
      initialized.value = true
      return
    }
    try {
      user.value = await authApi.me()
    } catch {
      logout()
    } finally {
      initialized.value = true
    }
  }

  function logout() {
    token.value = null
    user.value = null
    localStorage.removeItem(TOKEN_KEY)
  }

  return {
    token,
    user,
    initialized,
    isAuthenticated,
    authDialogVisible,
    authDialogReason,
    openAuthDialog,
    closeAuthDialog,
    requireAuth,
    login,
    register,
    fetchMe,
    logout,
  }
})
