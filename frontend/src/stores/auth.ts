import { defineStore } from 'pinia'
import { computed, ref } from 'vue'
import { authApi } from '@/api'
import { TOKEN_KEY } from '@/api/client'
import type { UserProfile } from '@/types'

export const useAuthStore = defineStore('auth', () => {
  const token = ref<string | null>(localStorage.getItem(TOKEN_KEY))
  const user = ref<UserProfile | null>(null)
  const initialized = ref(false)

  const isAuthenticated = computed(() => Boolean(token.value))

  function setSession(newToken: string, profile: UserProfile) {
    token.value = newToken
    user.value = profile
    localStorage.setItem(TOKEN_KEY, newToken)
  }

  async function login(identifier: string, password: string) {
    const res = await authApi.login(identifier, password)
    setSession(res.token, res.user)
    initialized.value = true
    return res
  }

  async function register(username: string, password: string, email?: string) {
    const res = await authApi.register({ username, password, email })
    setSession(res.token, res.user)
    initialized.value = true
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
    login,
    register,
    fetchMe,
    logout,
  }
})
