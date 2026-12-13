import { apiClient } from './client'
import type {
  AnalyticsOverview,
  AuthResponse,
  ExamType,
  GroupFacets,
  GroupListItem,
  GroupType,
  PageData,
  PaperDetail,
  PaperPreview,
  PaperSummary,
  PaperType,
  PracticeMode,
  PracticeSessionItem,
  ReviewQuestion,
  ScoreTrendPoint,
  SessionDetail,
  SessionItemStatus,
  SessionStatus,
  SessionSummary,
  UserProfile,
  WeaknessItem,
} from '@/types'

export const authApi = {
  login: (identifier: string, password: string) =>
    apiClient.post<unknown, AuthResponse>('/auth/login', { identifier, password }),
  register: (payload: { username: string; email?: string; password: string }) =>
    apiClient.post<unknown, AuthResponse>('/auth/register', payload),
  me: () => apiClient.get<unknown, UserProfile>('/auth/me'),
}

export const papersApi = {
  list: (params: {
    paper_type?: PaperType
    exam_type?: ExamType
    year?: number
    keyword?: string
    only_mine?: boolean
    page?: number
    page_size?: number
  }) => apiClient.get<unknown, PageData<PaperSummary>>('/papers', { params }),
  detail: (id: number) => apiClient.get<unknown, PaperDetail>(`/papers/${id}`),
  preview: (id: number) => apiClient.get<unknown, PaperPreview>(`/papers/${id}/preview`),
  createCustom: (payload: {
    title: string
    exam_type: ExamType
    time_limit_sec?: number | null
    is_public?: boolean
    items: { group_id: number; section_key?: string; sort_order?: number }[]
  }) => apiClient.post<unknown, PaperDetail>('/papers/custom', payload),
  updateCustom: (
    id: number,
    payload: {
      title: string
      exam_type: ExamType
      time_limit_sec?: number | null
      is_public?: boolean
      items: { group_id: number; section_key?: string; sort_order?: number }[]
    },
  ) => apiClient.put<unknown, PaperDetail>(`/papers/custom/${id}`, payload),
  deleteCustom: (id: number) =>
    apiClient.delete<unknown, { deleted: boolean }>(`/papers/custom/${id}`),
  generateCustom: (payload: {
    title?: string
    exam_type: ExamType
    template: 'standard_cet' | 'reading_focus' | 'listening_focus' | 'custom_quota'
    time_limit_sec?: number | null
    year_from?: number
    year_to?: number
    exclude_done?: boolean
    quota?: {
      writing: number
      listening_a: number
      listening_b: number
      listening_c: number
      banked_cloze: number
      long_reading: number
      careful_reading: number
      translation: number
    }
  }) => apiClient.post<unknown, PaperDetail>('/papers/custom/generate', payload),
}

export const groupsApi = {
  list: (params: {
    exam_type?: ExamType
    group_type?: GroupType
    sub_category?: string
    year_from?: number
    year_to?: number
    keyword?: string
    drill_filter?: string
    page?: number
    page_size?: number
  }) => apiClient.get<unknown, PageData<GroupListItem>>('/groups', { params }),
  facets: (exam_type?: ExamType) =>
    apiClient.get<unknown, GroupFacets>('/groups/facets', { params: { exam_type } }),
  preview: (id: number) => apiClient.get<unknown, PracticeSessionItem>(`/groups/${id}/preview`),
}

export const sessionsApi = {
  create: (payload: {
    mode: PracticeMode
    exam_type?: ExamType
    paper_id?: number
    group_ids?: number[]
    is_timed?: boolean
  }) => apiClient.post<unknown, SessionDetail>('/sessions', payload),
  list: (params?: {
    mode?: PracticeMode
    exam_type?: ExamType
    status?: SessionStatus
    page?: number
    page_size?: number
  }) => apiClient.get<unknown, PageData<SessionSummary>>('/sessions', { params }),
  detail: (id: number) => apiClient.get<unknown, SessionDetail>(`/sessions/${id}`),
  saveAnswers: (
    id: number,
    payload: {
      elapsed_sec?: number
      answers: { question_id: number; answer_text: string | null }[]
      items?: { item_id: number; elapsed_sec?: number; status?: SessionItemStatus }[]
    },
  ) => apiClient.put<unknown, { saved: boolean }>(`/sessions/${id}/answers`, payload),
  submit: (
    id: number,
    payload: {
      elapsed_sec?: number
      answers: { question_id: number; answer_text: string | null }[]
    },
  ) => apiClient.post<unknown, SessionDetail>(`/sessions/${id}/submit`, payload),
  submitItem: (
    id: number,
    itemId: number,
    payload: {
      elapsed_sec?: number
      answers: { question_id: number; answer_text: string | null }[]
    },
  ) => apiClient.post<unknown, SessionDetail>(`/sessions/${id}/items/${itemId}/submit`, payload),
  selfGrade: (sessionId: number, answerId: number, payload: { score: number; comment?: string }) =>
    apiClient.patch<unknown, SessionDetail>(
      `/sessions/${sessionId}/answers/${answerId}/self-grade`,
      payload,
    ),
  abandon: (id: number) =>
    apiClient.post<unknown, { abandoned: boolean }>(`/sessions/${id}/abandon`),
}

export const reviewApi = {
  list: (params: {
    tab?: 'wrong' | 'bookmarked' | 'all'
    exam_type?: ExamType
    group_type?: GroupType
    page?: number
    page_size?: number
  }) => apiClient.get<unknown, PageData<ReviewQuestion>>('/review/questions', { params }),
  update: (
    questionId: number,
    payload: { is_in_wrong_book?: boolean; is_bookmarked?: boolean; user_note?: string },
  ) => apiClient.patch<unknown, unknown>(`/review/questions/${questionId}`, payload),
  startWrongDrill: (payload: {
    exam_type?: ExamType
    group_type?: GroupType
    group_ids?: number[]
    limit?: number
  }) => apiClient.post<unknown, SessionDetail>('/review/drill', payload),
}

export const analyticsApi = {
  overview: (exam_type?: ExamType) =>
    apiClient.get<unknown, AnalyticsOverview>('/analytics/overview', { params: { exam_type } }),
  trends: (exam_type?: ExamType) =>
    apiClient.get<unknown, ScoreTrendPoint[]>('/analytics/trends', { params: { exam_type } }),
  weakness: (exam_type?: ExamType) =>
    apiClient.get<unknown, WeaknessItem[]>('/analytics/weakness', { params: { exam_type } }),
}
