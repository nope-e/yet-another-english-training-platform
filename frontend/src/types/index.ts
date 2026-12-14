export type ExamType = 'cet4' | 'cet6'
export type GroupType =
  | 'writing'
  | 'listening'
  | 'banked_cloze'
  | 'long_reading'
  | 'careful_reading'
  | 'translation'
export type QuestionType = 'single_choice' | 'word_bank' | 'paragraph_match' | 'subjective'
export type PaperType = 'official' | 'custom' | 'mock'
export type PracticeMode = 'full_paper' | 'group_drill' | 'custom_paper'
export type SessionStatus = 'in_progress' | 'submitted' | 'abandoned'
export type SessionItemStatus = 'pending' | 'in_progress' | 'completed'

export interface PageData<T> {
  items: T[]
  total: number
  page: number
  page_size: number
}

export interface UserProfile {
  id: number
  username: string
  display_name: string | null
  email: string | null
  avatar_url: string | null
  role: 'user' | 'admin'
  oidc_issuer: string | null
  oidc_sub: string | null
  last_login_at: string | null
  created_at: string
}

export interface OidcStatus {
  enabled: boolean
  configured: boolean
  provider_name: string
}

export interface OidcAuthorizeResponse {
  authorize_url: string
}

export interface OidcCallbackResponse {
  token: string
  user: UserProfile
  return_to: string
}

export interface AdminAuthStatus {
  password_login_enabled: boolean
  password_login_locked_by_admin: boolean
  oidc_enabled: boolean
  provider_name: string
}

export interface AdminMe {
  is_admin: boolean
  user_id: number
  username: string
  is_bootstrap_admin: boolean
}

export interface AdminOidcConfig {
  enabled: boolean
  provider_name: string
  issuer_url: string
  client_id: string
  client_secret_set: boolean
  redirect_uri: string
  scopes: string
  resource: string
  user_scope: string
  admin_scope: string
  sync_role_on_login: boolean
  disable_password_login_when_admin_exists: boolean
  auto_promote_first_user: boolean
  admin_emails: string
  admin_subjects: string
  updated_at: string
}

export interface UpdateOidcConfigPayload {
  enabled: boolean
  provider_name: string
  issuer_url: string
  client_id: string
  client_secret?: string | null
  clear_client_secret?: boolean
  redirect_uri: string
  scopes: string
  resource: string
  user_scope: string
  admin_scope: string
  sync_role_on_login: boolean
  disable_password_login_when_admin_exists: boolean
  auto_promote_first_user: boolean
  admin_emails: string
  admin_subjects: string
}

export interface TestOidcDiscoveryResponse {
  issuer: string
  authorization_endpoint: string
  token_endpoint: string
  userinfo_endpoint: string | null
  jwks_uri: string
  scopes_supported: string[]
}

export interface AdminUserListItem {
  id: number
  username: string
  display_name: string | null
  email: string | null
  avatar_url: string | null
  role: 'user' | 'admin'
  oidc_issuer: string | null
  oidc_sub: string | null
  last_login_at: string | null
  created_at: string
  updated_at: string
  session_count: number
  answer_count: number
  custom_paper_count: number
  wrong_book_count: number
  bookmarked_count: number
}

export interface AdminUserStats {
  total_sessions: number
  submitted_sessions: number
  in_progress_sessions: number
  total_answers: number
  correct_answers: number
  overall_accuracy: number
  average_scaled_score: number | null
  best_scaled_score: number | null
  total_elapsed_sec: number
  wrong_book_count: number
  bookmarked_count: number
  custom_paper_count: number
}

export interface AdminUserSessionItem {
  id: number
  mode: PracticeMode
  exam_type: ExamType
  paper_id: number | null
  paper_title: string | null
  status: SessionStatus
  total_questions: number
  correct_count: number
  scaled_score: number | null
  elapsed_sec: number
  started_at: string
  submitted_at: string | null
}

export interface AdminUserCustomPaperItem {
  id: number
  exam_type: ExamType
  title: string
  is_public: boolean
  time_limit_sec: number | null
  created_at: string
}

export interface AdminUserDetail {
  id: number
  username: string
  display_name: string | null
  email: string | null
  avatar_url: string | null
  role: 'user' | 'admin'
  oidc_issuer: string | null
  oidc_sub: string | null
  last_login_at: string | null
  created_at: string
  updated_at: string
  stats: AdminUserStats
  recent_sessions: AdminUserSessionItem[]
  custom_papers: AdminUserCustomPaperItem[]
}

export interface ClearUserDataResponse {
  sessions_deleted: number
  answers_deleted: number
  stats_deleted: number
  custom_papers_deleted: number
}

export interface PaperSummary {
  id: number
  paper_type: PaperType
  exam_type: ExamType
  title: string
  year: number | null
  month: number | null
  set_number: number | null
  created_by: number | null
  is_public: boolean
  time_limit_sec: number | null
  question_count: number
  group_count: number
  attempt_count: number
  best_scaled_score: number | null
  last_session_id: number | null
  last_session_status: string | null
  created_at: string
}

export interface PaperItemDetail {
  id: number
  group_id: number
  section_key: string
  sort_order: number
  start_no: number | null
  group_type: GroupType
  sub_category: string | null
  title: string | null
  intro: string | null
  question_count: number
  source_year: number | null
  source_month: number | null
}

export interface PaperDetail {
  id: number
  paper_type: PaperType
  exam_type: ExamType
  title: string
  year: number | null
  month: number | null
  set_number: number | null
  created_by: number | null
  is_public: boolean
  time_limit_sec: number | null
  metadata: Record<string, unknown>
  items: PaperItemDetail[]
}

export interface PaperPreview {
  id: number
  paper_type: PaperType
  exam_type: ExamType
  title: string
  year: number | null
  month: number | null
  set_number: number | null
  created_by: number | null
  is_public: boolean
  time_limit_sec: number | null
  total_questions: number
  items: PracticeSessionItem[]
}

export interface GroupListItem {
  id: number
  exam_type: ExamType
  group_type: GroupType
  sub_category: string | null
  title: string | null
  intro: string | null
  question_count: number
  source_year: number | null
  source_month: number | null
  has_audio: boolean
  audio_duration_sec: number | null
  attempt_count: number
  wrong_count: number
  has_bookmarked: boolean
}

export interface GroupFacets {
  years: number[]
  group_types: { value: string; count: number }[]
  sub_categories: { value: string; count: number }[]
}

export interface OptionItem {
  label: string
  text: string
}

export interface TimeRange {
  start: number
  end: number
}

export interface PracticeQuestion {
  id: number
  group_id: number
  order_in_group: number
  display_no: number | null
  default_no: number | null
  question_type: QuestionType
  stem: string
  options: OptionItem[] | null
  audio_start_sec: number | null
  audio_end_sec: number | null
  weight: number
  user_answer_id: number | null
  user_answer: string | null
  correct_answer: string | null
  reference_answer: string | null
  explanation: string | null
  is_correct: boolean | null
  score: number | null
  ai_feedback: { comment?: string; source?: string; graded_at?: string } | null
  is_in_wrong_book: boolean
  is_bookmarked: boolean
  user_note: string | null
}

export interface PracticeSessionItem {
  item_id: number
  group_id: number
  section_key: string
  sort_order: number
  start_no: number | null
  elapsed_sec: number
  status: SessionItemStatus
  exam_type: ExamType
  group_type: GroupType
  sub_category: string | null
  directions: string | null
  intro: string | null
  title: string | null
  content: Record<string, any>
  audio_asset_id: number | null
  audio_url: string | null
  audio_duration_sec: number | null
  audio_start_sec: number | null
  audio_end_sec: number | null
  source_year: number | null
  source_month: number | null
  questions: PracticeQuestion[]
}

export interface SectionScoreBreakdown {
  group_type: GroupType
  total_questions: number
  correct_count: number
  earned_score: number
  max_score: number
  accuracy: number
}

export interface SessionDetail {
  id: number
  mode: PracticeMode
  exam_type: ExamType
  paper_id: number | null
  paper_title: string | null
  status: SessionStatus
  is_timed: boolean
  time_limit_sec: number | null
  elapsed_sec: number
  total_questions: number
  correct_count: number
  objective_score: number | null
  scaled_score: number | null
  section_scores: {
    objective_max?: number
    subjective_earned?: number
    subjective_graded_max?: number
    sections?: SectionScoreBreakdown[]
  } | null
  started_at: string
  submitted_at: string | null
  items: PracticeSessionItem[]
}

export interface SessionSummary {
  id: number
  mode: PracticeMode
  exam_type: ExamType
  paper_id: number | null
  paper_title: string | null
  status: SessionStatus
  is_timed: boolean
  elapsed_sec: number
  total_questions: number
  correct_count: number
  objective_score: number | null
  scaled_score: number | null
  started_at: string
  submitted_at: string | null
}

export interface ReviewQuestion {
  question_id: number
  group_id: number
  exam_type: ExamType
  group_type: GroupType
  sub_category: string | null
  group_title: string | null
  source_year: number | null
  source_month: number | null
  default_no: number | null
  question_type: QuestionType
  stem: string
  options: OptionItem[] | null
  correct_answer: string | null
  attempt_count: number
  wrong_count: number
  last_is_correct: boolean | null
  last_answered_at: string | null
  is_in_wrong_book: boolean
  is_bookmarked: boolean
  user_note: string | null
}

export interface AnalyticsOverview {
  total_sessions: number
  submitted_sessions: number
  total_questions_answered: number
  overall_accuracy: number
  average_scaled_score: number | null
  best_scaled_score: number | null
  total_elapsed_sec: number
  wrong_book_count: number
  bookmarked_count: number
}

export interface ScoreTrendPoint {
  session_id: number
  exam_type: ExamType
  mode: PracticeMode
  title: string
  scaled_score: number
  accuracy: number
  submitted_at: string
}

export interface WeaknessItem {
  group_type: GroupType
  sub_category: string | null
  attempted: number
  correct: number
  wrong: number
  accuracy: number
}

export const GROUP_TYPE_LABELS: Record<GroupType, string> = {
  writing: '写作',
  listening: '听力',
  banked_cloze: '选词填空',
  long_reading: '长篇阅读',
  careful_reading: '仔细阅读',
  translation: '翻译',
}

export const PRACTICE_MODE_LABELS: Record<PracticeMode, string> = {
  full_paper: '整卷练习',
  group_drill: '分题专项',
  custom_paper: '自主组卷',
}
