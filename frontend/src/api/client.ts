import axios from 'axios'
import { ElMessage } from 'element-plus'
import router from '@/router'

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
    const message =
      error?.response?.data?.message || error?.message || '网络请求失败，请检查后端服务是否已启动'

    if (status === 401) {
      localStorage.removeItem(TOKEN_KEY)
      if (router.currentRoute.value.name !== 'login') {
        router.push({ name: 'login', query: { redirect: router.currentRoute.value.fullPath } })
      }
    }
    ElMessage.error(message)
    return Promise.reject(error)
  },
)
