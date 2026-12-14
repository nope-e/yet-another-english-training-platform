<script setup lang="ts">
import { onMounted, ref } from 'vue'
import { ElMessage, ElMessageBox } from 'element-plus'
import { Delete, InfoFilled, Refresh, Search, User, View, Brush } from '@element-plus/icons-vue'
import { adminApi } from '@/api'
import { useAuthStore } from '@/stores/auth'
import {
  PRACTICE_MODE_LABELS,
  type AdminUserDetail,
  type AdminUserListItem,
} from '@/types'

const auth = useAuthStore()

const loading = ref(false)
const users = ref<AdminUserListItem[]>([])
const total = ref(0)
const page = ref(1)
const pageSize = ref(20)
const keyword = ref('')
const roleFilter = ref<'' | 'user' | 'admin'>('')
const roleManagedByOidc = ref(false)

// Detail Drawer
const drawerVisible = ref(false)
const detailLoading = ref(false)
const selectedDetail = ref<AdminUserDetail | null>(null)
const actionLoadingId = ref<number | null>(null)

async function loadUsers() {
  loading.value = true
  try {
    const res = await adminApi.listUsers({
      keyword: keyword.value.trim() || undefined,
      role: roleFilter.value || undefined,
      page: page.value,
      page_size: pageSize.value,
    })
    users.value = res.items
    total.value = res.total
  } finally {
    loading.value = false
  }
}

async function loadOidcRoleMode() {
  try {
    const cfg = await adminApi.getOidcConfig()
    const hasRules = Boolean(
      cfg.admin_scope.trim() || cfg.admin_emails.trim() || cfg.admin_subjects.trim(),
    )
    roleManagedByOidc.value = Boolean(cfg.sync_role_on_login && hasRules)
  } catch {
    roleManagedByOidc.value = false
  }
}

onMounted(() => {
  void Promise.all([loadUsers(), loadOidcRoleMode()])
})

function handleSearch() {
  page.value = 1
  void loadUsers()
}

function handlePageChange(nextPage: number) {
  page.value = nextPage
  void loadUsers()
}

async function openUserDetail(userId: number) {
  drawerVisible.value = true
  detailLoading.value = true
  selectedDetail.value = null
  try {
    selectedDetail.value = await adminApi.getUserDetail(userId)
  } finally {
    detailLoading.value = false
  }
}

async function handleToggleRole(row: AdminUserListItem) {
  const targetRole = row.role === 'admin' ? 'user' : 'admin'
  const label = targetRole === 'admin' ? '设为管理员' : '降为普通用户'
  try {
    await ElMessageBox.confirm(
      `确定将用户「${row.display_name || row.username}」${label}吗？`,
      '修改用户角色',
      { type: 'warning', confirmButtonText: '确认修改', cancelButtonText: '取消' },
    )
  } catch {
    return
  }

  actionLoadingId.value = row.id
  try {
    await adminApi.updateUserRole(row.id, targetRole)
    ElMessage.success(`已将用户${label}`)
    await loadUsers()
    if (drawerVisible.value && selectedDetail.value?.id === row.id) {
      await openUserDetail(row.id)
    }
  } finally {
    actionLoadingId.value = null
  }
}

async function handleClearData(userId: number, name: string) {
  try {
    await ElMessageBox.confirm(
      `此操作将清空用户「${name}」的所有学习数据（包括所有练习记录、作答记录、错题本、收藏夹、题目统计以及自主创建的试卷），但保留该用户账号。操作不可恢复，是否继续？`,
      '清空用户数据',
      {
        type: 'warning',
        confirmButtonText: '确认清空',
        cancelButtonText: '取消',
        confirmButtonClass: 'el-button--warning',
      },
    )
  } catch {
    return
  }

  actionLoadingId.value = userId
  try {
    const res = await adminApi.clearUserData(userId)
    ElMessage.success(
      `已清空数据：练习 ${res.sessions_deleted} 条、作答 ${res.answers_deleted} 条、统计 ${res.stats_deleted} 条、自组卷 ${res.custom_papers_deleted} 份`,
    )
    await loadUsers()
    if (drawerVisible.value && selectedDetail.value?.id === userId) {
      await openUserDetail(userId)
    }
  } finally {
    actionLoadingId.value = null
  }
}

async function handleDeleteUser(userId: number, name: string) {
  try {
    await ElMessageBox.confirm(
      `确定永久删除用户「${name}」及其所有练习记录、答题记录、错题本和自组试卷吗？删除后不可恢复！`,
      '删除用户',
      {
        type: 'error',
        confirmButtonText: '永久删除',
        cancelButtonText: '取消',
        confirmButtonClass: 'el-button--danger',
      },
    )
  } catch {
    return
  }

  actionLoadingId.value = userId
  try {
    await adminApi.deleteUser(userId)
    ElMessage.success(`用户「${name}」已删除`)
    if (selectedDetail.value?.id === userId) {
      drawerVisible.value = false
      selectedDetail.value = null
    }
    await loadUsers()
  } finally {
    actionLoadingId.value = null
  }
}

function isSelf(userId: number) {
  return !auth.adminMe?.is_bootstrap_admin && auth.adminMe?.user_id === userId
}

function formatDate(iso: string | null) {
  if (!iso) return '-'
  return new Date(iso).toLocaleString('zh-CN')
}

function formatDuration(sec: number) {
  if (!sec || sec <= 0) return '0 分钟'
  const hours = Math.floor(sec / 3600)
  const mins = Math.floor((sec % 3600) / 60)
  if (hours > 0) return `${hours} 小时 ${mins} 分钟`
  return `${Math.max(1, mins)} 分钟`
}

function sessionStatusLabel(status: string) {
  if (status === 'submitted') return '已交卷'
  if (status === 'in_progress') return '进行中'
  return '已放弃'
}

function sessionStatusType(status: string) {
  if (status === 'submitted') return 'success'
  if (status === 'in_progress') return 'warning'
  return 'info'
}
</script>

<template>
  <div class="users-page">
    <div class="page-header">
      <div>
        <h2 class="page-title">用户管理</h2>
        <el-text type="info" size="small">
          查看平台用户详情、学习数据统计，支持清空用户数据与删除账号
        </el-text>
      </div>
      <el-button :icon="Refresh" @click="loadUsers">刷新列表</el-button>
    </div>

    <el-card shadow="never" style="margin-bottom: 16px">
      <div class="filter-bar">
        <el-input
          v-model="keyword"
          placeholder="搜索用户名 / 昵称 / 邮箱 / OIDC Sub"
          :prefix-icon="Search"
          clearable
          style="max-width: 340px"
          @keyup.enter="handleSearch"
          @clear="handleSearch"
        />
        <el-select
          v-model="roleFilter"
          placeholder="全部角色"
          clearable
          style="width: 140px"
          @change="handleSearch"
        >
          <el-option label="普通用户" value="user" />
          <el-option label="管理员" value="admin" />
        </el-select>
        <el-button type="primary" :icon="Search" @click="handleSearch">查询</el-button>
      </div>
    </el-card>

    <el-card shadow="never">
      <el-table :data="users" v-loading="loading" stripe style="width: 100%">
        <el-table-column label="用户" min-width="220">
          <template #default="{ row }">
            <div class="user-cell">
              <el-avatar
                :size="34"
                :src="row.avatar_url || undefined"
                :icon="User"
                class="user-avatar"
              />
              <div class="user-cell-meta">
                <div class="user-cell-name">
                  <span>{{ row.display_name || row.username }}</span>
                  <el-tag
                    v-if="isSelf(row.id)"
                    size="small"
                    type="info"
                    effect="plain"
                    style="margin-left: 6px"
                  >
                    当前账号
                  </el-tag>
                </div>
                <el-text type="info" size="small" truncated>
                  @{{ row.username }}{{ row.email ? ` · ${row.email}` : '' }}
                </el-text>
              </div>
            </div>
          </template>
        </el-table-column>

        <el-table-column width="120">
          <template #header>
            <span style="display: inline-flex; align-items: center; gap: 4px">
              角色
              <el-tooltip
                v-if="roleManagedByOidc"
                content="已开启 OIDC 角色自动同步，用户角色由身份提供商权限决定，不可在此手动修改"
                placement="top"
              >
                <el-icon style="color: var(--el-text-color-secondary); cursor: help">
                  <InfoFilled />
                </el-icon>
              </el-tooltip>
            </span>
          </template>
          <template #default="{ row }">
            <el-tag :type="row.role === 'admin' ? 'danger' : 'info'" size="small">
              {{ row.role === 'admin' ? '管理员' : '普通用户' }}
            </el-tag>
          </template>
        </el-table-column>

        <el-table-column label="学习数据" min-width="210">
          <template #default="{ row }">
            <div class="stats-pills">
              <el-tag size="small" effect="plain">练习 {{ row.session_count }}</el-tag>
              <el-tag size="small" effect="plain" type="success">作答 {{ row.answer_count }}</el-tag>
              <el-tag size="small" effect="plain" type="warning">错题 {{ row.wrong_book_count }}</el-tag>
              <el-tag size="small" effect="plain" type="info">组卷 {{ row.custom_paper_count }}</el-tag>
            </div>
          </template>
        </el-table-column>

        <el-table-column label="最近登录" width="170">
          <template #default="{ row }">
            <el-text size="small">{{ formatDate(row.last_login_at) }}</el-text>
          </template>
        </el-table-column>

        <el-table-column label="创建时间" width="170">
          <template #default="{ row }">
            <el-text size="small">{{ formatDate(row.created_at) }}</el-text>
          </template>
        </el-table-column>

        <el-table-column label="操作" :width="roleManagedByOidc ? 210 : 260" fixed="right">
          <template #default="{ row }">
            <el-space :size="4">
              <el-button link type="primary" size="small" :icon="View" @click="openUserDetail(row.id)">
                详情
              </el-button>
              <el-button
                v-if="!roleManagedByOidc"
                link
                type="info"
                size="small"
                :disabled="isSelf(row.id) || actionLoadingId === row.id"
                @click="handleToggleRole(row)"
              >
                {{ row.role === 'admin' ? '取消管理' : '设为管理' }}
              </el-button>
              <el-button
                link
                type="warning"
                size="small"
                :icon="Brush"
                :disabled="actionLoadingId === row.id"
                @click="handleClearData(row.id, row.display_name || row.username)"
              >
                清空数据
              </el-button>
              <el-button
                link
                type="danger"
                size="small"
                :icon="Delete"
                :disabled="isSelf(row.id) || actionLoadingId === row.id"
                @click="handleDeleteUser(row.id, row.display_name || row.username)"
              >
                删除
              </el-button>
            </el-space>
          </template>
        </el-table-column>
      </el-table>

      <div class="pagination-wrap">
        <el-pagination
          background
          layout="total, prev, pager, next"
          :total="total"
          :current-page="page"
          :page-size="pageSize"
          @current-change="handlePageChange"
        />
      </div>
    </el-card>

    <!-- User Detail Drawer -->
    <el-drawer
      v-model="drawerVisible"
      title="用户详情"
      size="680px"
      destroy-on-close
    >
      <div v-loading="detailLoading" class="detail-body">
        <template v-if="selectedDetail">
          <div class="detail-profile">
            <el-avatar
              :size="54"
              :src="selectedDetail.avatar_url || undefined"
              :icon="User"
              class="user-avatar"
            />
            <div style="flex: 1; min-width: 0">
              <div style="display: flex; align-items: center; gap: 8px">
                <span class="detail-name">
                  {{ selectedDetail.display_name || selectedDetail.username }}
                </span>
                <el-tag :type="selectedDetail.role === 'admin' ? 'danger' : 'info'" size="small">
                  {{ selectedDetail.role === 'admin' ? '管理员' : '普通用户' }}
                </el-tag>
              </div>
              <el-text type="info" size="small">
                ID: {{ selectedDetail.id }} · 用户名: {{ selectedDetail.username }}
                {{ selectedDetail.email ? `· ${selectedDetail.email}` : '' }}
              </el-text>
            </div>
          </div>

          <el-descriptions :column="2" border size="small" style="margin-top: 16px">
            <el-descriptions-item label="OIDC Issuer" :span="2">
              <span class="mono-text">{{ selectedDetail.oidc_issuer || '无（非 OIDC 账号）' }}</span>
            </el-descriptions-item>
            <el-descriptions-item label="OIDC Subject (sub)" :span="2">
              <span class="mono-text">{{ selectedDetail.oidc_sub || '-' }}</span>
            </el-descriptions-item>
            <el-descriptions-item label="最近登录">
              {{ formatDate(selectedDetail.last_login_at) }}
            </el-descriptions-item>
            <el-descriptions-item label="首次创建">
              {{ formatDate(selectedDetail.created_at) }}
            </el-descriptions-item>
          </el-descriptions>

          <h4 class="section-heading">学习统计</h4>
          <el-row :gutter="10">
            <el-col :span="6">
              <el-card shadow="never" class="stat-mini">
                <div class="stat-val">{{ selectedDetail.stats.total_sessions }}</div>
                <div class="stat-lbl">总练习（已交 {{ selectedDetail.stats.submitted_sessions }}）</div>
              </el-card>
            </el-col>
            <el-col :span="6">
              <el-card shadow="never" class="stat-mini">
                <div class="stat-val">{{ selectedDetail.stats.total_answers }}</div>
                <div class="stat-lbl">总答题（正确率 {{ selectedDetail.stats.overall_accuracy }}%）</div>
              </el-card>
            </el-col>
            <el-col :span="6">
              <el-card shadow="never" class="stat-mini">
                <div class="stat-val">
                  {{ selectedDetail.stats.best_scaled_score ?? '-' }}
                </div>
                <div class="stat-lbl">
                  最高估分（均 {{ selectedDetail.stats.average_scaled_score ?? '-' }}）
                </div>
              </el-card>
            </el-col>
            <el-col :span="6">
              <el-card shadow="never" class="stat-mini">
                <div class="stat-val">{{ selectedDetail.stats.wrong_book_count }}</div>
                <div class="stat-lbl">错题 / 收藏 {{ selectedDetail.stats.bookmarked_count }}</div>
              </el-card>
            </el-col>
          </el-row>
          <el-text type="info" size="small" style="display: block; margin-top: 8px">
            累计练习时长：{{ formatDuration(selectedDetail.stats.total_elapsed_sec) }} · 自主组卷：{{
              selectedDetail.stats.custom_paper_count
            }}
            份
          </el-text>

          <h4 class="section-heading">最近练习记录（最多 20 条）</h4>
          <el-table
            :data="selectedDetail.recent_sessions"
            size="small"
            border
            empty-text="暂无练习记录"
          >
            <el-table-column label="试卷 / 模式" min-width="170">
              <template #default="{ row }">
                <div>{{ row.paper_title || PRACTICE_MODE_LABELS[row.mode as keyof typeof PRACTICE_MODE_LABELS] }}</div>
                <el-text type="info" size="small">
                  {{ row.exam_type.toUpperCase() }} · {{ PRACTICE_MODE_LABELS[row.mode as keyof typeof PRACTICE_MODE_LABELS] }}
                </el-text>
              </template>
            </el-table-column>
            <el-table-column label="状态" width="84">
              <template #default="{ row }">
                <el-tag :type="sessionStatusType(row.status)" size="small">
                  {{ sessionStatusLabel(row.status) }}
                </el-tag>
              </template>
            </el-table-column>
            <el-table-column label="成绩" width="90">
              <template #default="{ row }">
                <span v-if="row.scaled_score != null">{{ row.scaled_score }} 分</span>
                <span v-else>{{ row.correct_count }}/{{ row.total_questions }}</span>
              </template>
            </el-table-column>
            <el-table-column label="开始时间" width="150">
              <template #default="{ row }">
                {{ formatDate(row.started_at) }}
              </template>
            </el-table-column>
          </el-table>

          <h4 class="section-heading">自主创建的试卷（{{ selectedDetail.custom_papers.length }}）</h4>
          <el-table
            :data="selectedDetail.custom_papers"
            size="small"
            border
            empty-text="暂无自组试卷"
          >
            <el-table-column prop="title" label="标题" min-width="180" />
            <el-table-column label="级别" width="80">
              <template #default="{ row }">{{ row.exam_type.toUpperCase() }}</template>
            </el-table-column>
            <el-table-column label="可见性" width="80">
              <template #default="{ row }">
                <el-tag size="small" :type="row.is_public ? 'success' : 'info'">
                  {{ row.is_public ? '公开' : '私有' }}
                </el-tag>
              </template>
            </el-table-column>
            <el-table-column label="创建时间" width="150">
              <template #default="{ row }">{{ formatDate(row.created_at) }}</template>
            </el-table-column>
          </el-table>
        </template>
      </div>

      <template #footer v-if="selectedDetail">
        <div class="drawer-footer">
          <el-button
            type="warning"
            plain
            :icon="Brush"
            :loading="actionLoadingId === selectedDetail.id"
            @click="
              handleClearData(
                selectedDetail.id,
                selectedDetail.display_name || selectedDetail.username,
              )
            "
          >
            清空该用户数据
          </el-button>
          <el-button
            type="danger"
            :icon="Delete"
            :disabled="isSelf(selectedDetail.id)"
            :loading="actionLoadingId === selectedDetail.id"
            @click="
              handleDeleteUser(
                selectedDetail.id,
                selectedDetail.display_name || selectedDetail.username,
              )
            "
          >
            删除该用户
          </el-button>
        </div>
      </template>
    </el-drawer>
  </div>
</template>

<style scoped>
.page-header {
  display: flex;
  align-items: flex-start;
  justify-content: space-between;
  gap: 16px;
  margin-bottom: 18px;
  flex-wrap: wrap;
}

.page-title {
  margin: 0 0 4px;
  font-size: 20px;
  font-weight: 700;
  color: var(--el-text-color-primary);
}

.filter-bar {
  display: flex;
  gap: 10px;
  flex-wrap: wrap;
  align-items: center;
}

.user-cell {
  display: flex;
  align-items: center;
  gap: 10px;
}

.user-avatar {
  background-color: var(--el-color-primary-light-8);
  color: var(--el-color-primary);
  flex-shrink: 0;
}

.user-cell-meta {
  min-width: 0;
  display: flex;
  flex-direction: column;
}

.user-cell-name {
  font-weight: 600;
  font-size: 13px;
  color: var(--el-text-color-primary);
  display: flex;
  align-items: center;
}

.stats-pills {
  display: flex;
  flex-wrap: wrap;
  gap: 4px;
}

.pagination-wrap {
  margin-top: 16px;
  display: flex;
  justify-content: flex-end;
}

.detail-body {
  min-height: 200px;
}

.detail-profile {
  display: flex;
  align-items: center;
  gap: 14px;
}

.detail-name {
  font-size: 18px;
  font-weight: 700;
  color: var(--el-text-color-primary);
}

.mono-text {
  font-family: ui-monospace, SFMono-Regular, Menlo, Monaco, Consolas, monospace;
  font-size: 12px;
  word-break: break-all;
}

.section-heading {
  margin: 20px 0 10px;
  font-size: 14px;
  font-weight: 700;
  color: var(--el-text-color-primary);
}

.stat-mini {
  text-align: center;
}

.stat-mini :deep(.el-card__body) {
  padding: 12px 8px;
}

.stat-val {
  font-size: 20px;
  font-weight: 700;
  color: var(--el-color-primary);
}

.stat-lbl {
  font-size: 11px;
  color: var(--el-text-color-secondary);
  margin-top: 4px;
}

.drawer-footer {
  display: flex;
  justify-content: flex-end;
  gap: 10px;
}
</style>
