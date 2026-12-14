import axios from 'axios'
import { ElMessage } from 'element-plus'

export const TOKEN_KEY = 'yaet_auth_token'
export const ADMIN_TOKEN_KEY = 'yaet_admin_token'

export const apiClient = axios.create({
  baseURL: '/api/v1',
  timeout: 20000,
})

apiClient.interceptors.request.use((config) => {
  const url = config.url || ''
  if (url.startsWith('/admin')) {
    const adminToken = localStorage.getItem(ADMIN_TOKEN_KEY) || localStorage.getItem(TOKEN_KEY)
    if (adminToken) {
      config.headers.Authorization = `Bearer ${adminToken}`
    }
  } else {
    const token = localStorage.getItem(TOKEN_KEY)
    if (token) {
      config.headers.Authorization = `Bearer ${token}`
    }
  }
  return config
})

apiClient.interceptors.response.use(
  (response) => response.data.data,
  (error) => {
    const status = error?.response?.status
    const url: string = error?.config?.url || ''
    const message =
      error?.response?.data?.message || error?.message || '网络请求失败，请检查后端服务是否已启动'

    if (status === 401) {
      if (url.startsWith('/admin')) {
        if (url.includes('/admin/auth/me')) {
          return Promise.reject(error)
        }
        if (localStorage.getItem(ADMIN_TOKEN_KEY)) {
          localStorage.removeItem(ADMIN_TOKEN_KEY)
        }
        ElMessage.warning(message || '管理员登录状态已失效，请重新登录')
        return Promise.reject(error)
      }

      localStorage.removeItem(TOKEN_KEY)
      // Silent expiry during initial /auth/me check so guests can keep browsing papers uninterrupted
      if (url.includes('/auth/me')) {
        return Promise.reject(error)
      }
      ElMessage.warning(message || '请先登录后再执行该操作')
      return Promise.reject(error)
    }

    ElMessage.error(message)
    return Promise.reject(error)
  },
)
