import axios from 'axios'
import { ElMessage } from 'element-plus'

export const TOKEN_KEY = 'yaet_auth_token'

export const apiClient = axios.create({
  baseURL: '/api/v1',
  timeout: 20000,
})

apiClient.interceptors.request.use((config) => {
  const token = localStorage.getItem(TOKEN_KEY)
  if (token) {
    config.headers.Authorization = `Bearer ${token}`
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
      localStorage.removeItem(TOKEN_KEY)
      // Silent expiry during initial /auth/me check so guests can keep browsing papers uninterrupted
      if (url.includes('/auth/me')) {
        return Promise.reject(error)
      }
      ElMessage.warning('请先登录账号后再执行做题或评分操作')
      return Promise.reject(error)
    }

    ElMessage.error(message)
    return Promise.reject(error)
  },
)
