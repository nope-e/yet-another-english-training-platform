import { createRouter, createWebHistory } from 'vue-router'
import { useAuthStore } from '@/stores/auth'

const router = createRouter({
  history: createWebHistory(import.meta.env.BASE_URL),
  routes: [
    {
      path: '/login',
      name: 'login',
      component: () => import('@/views/AuthView.vue'),
      meta: { guestOnly: true },
    },
    {
      path: '/',
      component: () => import('@/layouts/MainLayout.vue'),
      redirect: '/dashboard',
      meta: { requiresAuth: true },
      children: [
        {
          path: 'dashboard',
          name: 'dashboard',
          component: () => import('@/views/DashboardView.vue'),
        },
        {
          path: 'papers',
          name: 'papers',
          component: () => import('@/views/PapersView.vue'),
        },
        {
          path: 'drill',
          name: 'drill',
          component: () => import('@/views/GroupDrillView.vue'),
        },
        {
          path: 'builder',
          name: 'builder',
          component: () => import('@/views/CustomBuilderView.vue'),
        },
        {
          path: 'review',
          name: 'review',
          component: () => import('@/views/ReviewBookView.vue'),
        },
      ],
    },
    {
      path: '/practice/:sessionId',
      name: 'practice',
      component: () => import('@/views/PracticeSessionView.vue'),
      meta: { requiresAuth: true },
    },
    {
      path: '/practice/:sessionId/report',
      name: 'practice-report',
      component: () => import('@/views/PracticeReportView.vue'),
      meta: { requiresAuth: true },
    },
  ],
})

router.beforeEach(async (to) => {
  const auth = useAuthStore()
  if (!auth.initialized) {
    await auth.fetchMe()
  }
  if (to.meta.requiresAuth && !auth.isAuthenticated) {
    return { name: 'login', query: { redirect: to.fullPath } }
  }
  if (to.meta.guestOnly && auth.isAuthenticated) {
    return { name: 'dashboard' }
  }
  return true
})

export default router
