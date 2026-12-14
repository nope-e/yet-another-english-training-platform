import { defineStore } from 'pinia'
import { computed, ref } from 'vue'
import { adminApi, authApi } from '@/api'
import { ADMIN_TOKEN_KEY, TOKEN_KEY } from '@/api/client'
import type { AdminMe, OidcStatus, UserProfile } from '@/types'

export const useAuthStore = defineStore('auth', () => {
  const token = ref<string | null>(localStorage.getItem(TOKEN_KEY))
  const user = ref<UserProfile | null>(null)
  const initialized = ref(false)

  // Admin session (supports both OIDC admin user and bootstrap ADMIN_PASSWORD)
  const adminToken = ref<string | null>(localStorage.getItem(ADMIN_TOKEN_KEY))
  const adminMe = ref<AdminMe | null>(null)

  // Public OIDC status cache
  const oidcStatus = ref<OidcStatus | null>(null)
  const oidcLoading = ref(false)

  // Global Element Plus Login Dialog state for seamless guest -> authenticated upgrade
  const authDialogVisible = ref(false)
  const authDialogReason = ref('')

  const isAuthenticated = computed(() => Boolean(token.value && user.value))
  const isUserAdmin = computed(() => user.value?.role === 'admin')
  const displayName = computed(
    () => user.value?.display_name || user.value?.username || '学习者',
  )

  function setSession(newToken: string, profile: UserProfile) {
    token.value = newToken
    user.value = profile
    localStorage.setItem(TOKEN_KEY, newToken)
  }

  function openAuthDialog(reason = '', _onSuccess?: () => void | Promise<void>) {
    authDialogReason.value = reason
    authDialogVisible.value = true
    void fetchOidcStatus()
  }

  function closeAuthDialog() {
    authDialogVisible.value = false
  }

  async function requireAuth(action: () => void | Promise<void>, reason?: string) {
    if (isAuthenticated.value) {
      await action()
      return true
    }
    openAuthDialog(
      reason || '游客模式支持浏览与导出试卷，登录后即可在线作答、自动判分与同步错题本。',
    )
    return false
  }

  async function fetchOidcStatus(force = false) {
    if (oidcStatus.value && !force) return oidcStatus.value
    oidcLoading.value = true
    try {
      oidcStatus.value = await authApi.oidcStatus()
      return oidcStatus.value
    } catch {
      return null
    } finally {
      oidcLoading.value = false
    }
  }

  async function startOidcLogin(redirectPath?: string) {
    const target =
      redirectPath || `${window.location.pathname}${window.location.search}${window.location.hash}`
    const res = await authApi.oidcAuthorize(target)
    window.location.href = res.authorize_url
  }

  async function completeOidcCallback(code: string, state: string) {
    const res = await authApi.oidcCallback(code, state)
    setSession(res.token, res.user)
    initialized.value = true
    authDialogVisible.value = false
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
    if (adminMe.value && !adminMe.value.is_bootstrap_admin) {
      adminMe.value = null
    }
  }

  async function adminLoginWithPassword(password: string) {
    const res = await adminApi.login(password)
    adminToken.value = res.token
    localStorage.setItem(ADMIN_TOKEN_KEY, res.token)
    adminMe.value = await adminApi.me()
    return adminMe.value
  }

  async function fetchAdminMe(): Promise<AdminMe | null> {
    if (!adminToken.value && !token.value) {
      adminMe.value = null
      return null
    }
    try {
      adminMe.value = await adminApi.me()
      return adminMe.value
    } catch {
      adminMe.value = null
      if (adminToken.value) {
        adminToken.value = null
        localStorage.removeItem(ADMIN_TOKEN_KEY)
      }
      return null
    }
  }

  function adminLogout() {
    if (adminToken.value) {
      adminToken.value = null
      localStorage.removeItem(ADMIN_TOKEN_KEY)
    } else {
      logout()
    }
    adminMe.value = null
  }

  return {
    token,
    user,
    initialized,
    adminToken,
    adminMe,
    oidcStatus,
    oidcLoading,
    isAuthenticated,
    isUserAdmin,
    displayName,
    authDialogVisible,
    authDialogReason,
    openAuthDialog,
    closeAuthDialog,
    requireAuth,
    fetchOidcStatus,
    startOidcLogin,
    completeOidcCallback,
    fetchMe,
    logout,
    adminLoginWithPassword,
    fetchAdminMe,
    adminLogout,
  }
})
