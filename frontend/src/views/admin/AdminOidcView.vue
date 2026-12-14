<script setup lang="ts">
import { computed, onMounted, reactive, ref } from 'vue'
import { ElMessage } from 'element-plus'
import { Check, Connection, CopyDocument, Refresh } from '@element-plus/icons-vue'
import { adminApi } from '@/api'
import type { TestOidcDiscoveryResponse } from '@/types'

const loading = ref(false)
const saving = ref(false)
const testing = ref(false)
const clientSecretSet = ref(false)
const clearClientSecret = ref(false)
const updatedAt = ref<string | null>(null)
const discoveryResult = ref<TestOidcDiscoveryResponse | null>(null)

const form = reactive({
  enabled: false,
  provider_name: 'OIDC 单点登录',
  issuer_url: '',
  client_id: '',
  client_secret: '',
  redirect_uri: '',
  scopes: 'openid profile email',
  resource: '',
  user_scope: '',
  admin_scope: '',
  sync_role_on_login: true,
  disable_password_login_when_admin_exists: true,
  auto_promote_first_user: true,
  admin_emails: '',
  admin_subjects: '',
})

const suggestedRedirectUri = computed(() => `${window.location.origin}/auth/oidc/callback`)

async function loadConfig() {
  loading.value = true
  try {
    const cfg = await adminApi.getOidcConfig()
    form.enabled = cfg.enabled
    form.provider_name = cfg.provider_name
    form.issuer_url = cfg.issuer_url
    form.client_id = cfg.client_id
    form.client_secret = ''
    form.redirect_uri = cfg.redirect_uri
    form.scopes = cfg.scopes
    form.resource = cfg.resource || ''
    form.user_scope = cfg.user_scope || ''
    form.admin_scope = cfg.admin_scope || ''
    form.sync_role_on_login = cfg.sync_role_on_login
    form.disable_password_login_when_admin_exists = cfg.disable_password_login_when_admin_exists
    form.auto_promote_first_user = cfg.auto_promote_first_user
    form.admin_emails = cfg.admin_emails
    form.admin_subjects = cfg.admin_subjects
    clientSecretSet.value = cfg.client_secret_set
    clearClientSecret.value = false
    updatedAt.value = cfg.updated_at
  } finally {
    loading.value = false
  }
}

onMounted(() => {
  void loadConfig()
})

function fillSuggestedRedirect() {
  form.redirect_uri = suggestedRedirectUri.value
}

async function copySuggestedRedirect() {
  try {
    await navigator.clipboard.writeText(form.redirect_uri || suggestedRedirectUri.value)
    ElMessage.success('已复制回调地址到剪贴板')
  } catch {
    ElMessage.info(`回调地址：${form.redirect_uri || suggestedRedirectUri.value}`)
  }
}

async function handleTestDiscovery() {
  if (!form.issuer_url.trim()) {
    ElMessage.warning('请先填写 Issuer URL')
    return
  }
  testing.value = true
  discoveryResult.value = null
  try {
    discoveryResult.value = await adminApi.testOidcDiscovery(form.issuer_url.trim())
    ElMessage.success('OIDC Discovery 连通性测试成功')
  } finally {
    testing.value = false
  }
}

async function handleSave() {
  saving.value = true
  try {
    const saved = await adminApi.updateOidcConfig({
      enabled: form.enabled,
      provider_name: form.provider_name,
      issuer_url: form.issuer_url,
      client_id: form.client_id,
      client_secret: form.client_secret.trim() ? form.client_secret.trim() : null,
      clear_client_secret: clearClientSecret.value,
      redirect_uri: form.redirect_uri,
      scopes: form.scopes,
      resource: form.resource,
      user_scope: form.user_scope,
      admin_scope: form.admin_scope,
      sync_role_on_login: form.sync_role_on_login,
      disable_password_login_when_admin_exists: form.disable_password_login_when_admin_exists,
      auto_promote_first_user: form.auto_promote_first_user,
      admin_emails: form.admin_emails,
      admin_subjects: form.admin_subjects,
    })
    form.client_secret = ''
    clientSecretSet.value = saved.client_secret_set
    clearClientSecret.value = false
    updatedAt.value = saved.updated_at
    ElMessage.success('OIDC 配置已保存')
  } finally {
    saving.value = false
  }
}

function formatDate(iso: string | null) {
  if (!iso) return '-'
  return new Date(iso).toLocaleString('zh-CN')
}
</script>

<template>
  <div class="oidc-page" v-loading="loading">
    <div class="page-header">
      <div>
        <h2 class="page-title">OIDC 单点登录配置</h2>
        <el-text type="info" size="small">
          配置外部 OpenID Connect 身份提供商（如 Authelia、Authentik、Keycloak、Casdoor、Logto、Zitadel 等）
        </el-text>
      </div>
      <el-space>
        <el-text v-if="updatedAt" type="info" size="small">
          上次更新：{{ formatDate(updatedAt) }}
        </el-text>
        <el-button :icon="Refresh" @click="loadConfig">刷新</el-button>
      </el-space>
    </div>

    <el-card shadow="never" class="config-card">
      <el-form label-position="top" @submit.prevent="handleSave">
        <el-row :gutter="20">
          <el-col :xs="24" :md="12">
            <el-form-item label="启用 OIDC 登录">
              <el-switch
                v-model="form.enabled"
                active-text="已启用"
                inactive-text="未启用"
              />
            </el-form-item>
          </el-col>
          <el-col :xs="24" :md="12">
            <el-form-item label="登录按钮 / 提供商名称">
              <el-input
                v-model="form.provider_name"
                placeholder="例如：公司统一认证 / Authentik / Keycloak"
                maxlength="100"
              />
            </el-form-item>
          </el-col>
        </el-row>

        <el-form-item label="Issuer URL（不含 /.well-known/openid-configuration）">
          <div class="inline-row">
            <el-input
              v-model="form.issuer_url"
              placeholder="例如：https://auth.example.com/realms/main"
              clearable
            />
            <el-button
              :icon="Connection"
              :loading="testing"
              @click="handleTestDiscovery"
            >
              测试 Discovery
            </el-button>
          </div>
          <el-text type="info" size="small">
            系统会自动请求 <code>{Issuer URL}/.well-known/openid-configuration</code> 获取授权、令牌和 JWKS 端点
          </el-text>
        </el-form-item>

        <el-alert
          v-if="discoveryResult"
          type="success"
          :closable="true"
          title="OIDC Discovery 解析成功"
          style="margin-bottom: 18px"
          @close="discoveryResult = null"
        >
          <div class="discovery-details">
            <div><strong>Issuer:</strong> {{ discoveryResult.issuer }}</div>
            <div><strong>Authorization:</strong> {{ discoveryResult.authorization_endpoint }}</div>
            <div><strong>Token:</strong> {{ discoveryResult.token_endpoint }}</div>
            <div v-if="discoveryResult.userinfo_endpoint">
              <strong>UserInfo:</strong> {{ discoveryResult.userinfo_endpoint }}
            </div>
            <div><strong>JWKS URI:</strong> {{ discoveryResult.jwks_uri }}</div>
          </div>
        </el-alert>

        <el-row :gutter="20">
          <el-col :xs="24" :md="12">
            <el-form-item label="Client ID">
              <el-input v-model="form.client_id" placeholder="OIDC 应用 Client ID" clearable />
            </el-form-item>
          </el-col>

          <el-col :xs="24" :md="12">
            <el-form-item>
              <template #label>
                <span>Client Secret</span>
                <el-tag
                  v-if="clientSecretSet && !clearClientSecret"
                  size="small"
                  type="success"
                  effect="light"
                  style="margin-left: 8px"
                >
                  已保存密钥
                </el-tag>
              </template>
              <el-input
                v-model="form.client_secret"
                type="password"
                show-password
                :disabled="clearClientSecret"
                :placeholder="
                  clientSecretSet
                    ? '留空则保持当前密钥不变，输入新值可覆盖'
                    : '输入 Client Secret（公开 PKCE 客户端可留空）'
                "
              />
              <el-checkbox
                v-if="clientSecretSet"
                v-model="clearClientSecret"
                style="margin-top: 4px"
              >
                清空已保存的 Client Secret（切换为无密钥 PKCE 客户端）
              </el-checkbox>
            </el-form-item>
          </el-col>
        </el-row>

        <el-form-item label="Redirect URI（回调地址）">
          <div class="inline-row">
            <el-input
              v-model="form.redirect_uri"
              :placeholder="suggestedRedirectUri"
              clearable
            />
            <el-button @click="fillSuggestedRedirect">填入当前地址</el-button>
            <el-button :icon="CopyDocument" @click="copySuggestedRedirect">复制</el-button>
          </div>
          <el-text type="info" size="small">
            请将此回调地址同步添加到 OIDC 提供商的允许回调列表（Allowed Redirect URIs）中
          </el-text>
        </el-form-item>

        <el-form-item label="基础 Scopes">
          <el-input v-model="form.scopes" placeholder="openid profile email" />
          <el-text type="info" size="small">
            以空格分隔，必须包含 <code>openid</code>，推荐 <code>openid profile email</code>（下方配置的权限 Scope 会自动合并申请，无需重复填写）
          </el-text>
        </el-form-item>

        <el-divider content-position="left">RBAC 权限 Scope 映射（Logto / RFC 8707）</el-divider>

        <el-alert
          type="info"
          :closable="false"
          show-icon
          style="margin-bottom: 16px"
          title="Logto 使用指南：在 Logto 控制台创建 API Resource 并定义如 yaet:read、yaet:edit 权限，将其绑定到角色后在此填入 Resource 与 Scope，登录时会自动通过 JWKS 校验 JWT Access Token 中的实际签发权限。"
        />

        <el-form-item label="API Resource Indicator（RFC 8707 resource 参数）">
          <el-input
            v-model="form.resource"
            placeholder="例如：https://api.yaet.example.com（Logto 必填，用于签发带 scope 的 JWT Access Token）"
            clearable
          />
          <el-text type="info" size="small">
            填写后会在授权和换取 Token 时自动附加 <code>resource</code> 参数，并严格校验返回 JWT Access Token 的签名与 <code>aud</code>
          </el-text>
        </el-form-item>

        <el-row :gutter="20">
          <el-col :xs="24" :md="12">
            <el-form-item label="普通用户准入 Scope（可选）">
              <el-input
                v-model="form.user_scope"
                placeholder="例如：yaet:read（留空则不限制）"
                clearable
              />
              <el-text type="info" size="small">
                配置后，用户必须具备此 Scope（或管理员 Scope）才允许登录，否则拒绝访问；支持空格/逗号分隔多个（满足任一即可）
              </el-text>
            </el-form-item>
          </el-col>
          <el-col :xs="24" :md="12">
            <el-form-item label="管理员权限 Scope（可选）">
              <el-input
                v-model="form.admin_scope"
                placeholder="例如：yaet:edit"
                clearable
              />
              <el-text type="info" size="small">
                签发结果包含此 Scope 时自动授予平台管理员权限；支持空格/逗号分隔多个（满足任一即可）
              </el-text>
            </el-form-item>
          </el-col>
        </el-row>

        <el-form-item label="每次登录按 IdP 权限同步角色">
          <el-switch
            v-model="form.sync_role_on_login"
            active-text="开启（IdP 收回管理员 Scope 后下次登录自动降为普通用户）"
            inactive-text="关闭（仅自动升级，不自动降级）"
          />
        </el-form-item>

        <el-divider content-position="left">后台安全选项</el-divider>

        <el-form-item label="存在管理员时禁用管理员密码登录">
          <el-switch
            v-model="form.disable_password_login_when_admin_exists"
            active-text="开启（推荐：只要系统已有任意管理员，即关闭 ADMIN_PASSWORD 登录并使其会话失效）"
            inactive-text="关闭（允许同时使用 ADMIN_PASSWORD 登录后台）"
          />
        </el-form-item>

        <el-divider content-position="left">兜底管理员分配规则</el-divider>

        <el-form-item label="首个 OIDC 登录用户自动设为管理员">
          <el-switch
            v-model="form.auto_promote_first_user"
            active-text="开启（当系统中尚无管理员时生效）"
            inactive-text="关闭"
          />
        </el-form-item>

        <el-row :gutter="20">
          <el-col :xs="24" :md="12">
            <el-form-item label="管理员邮箱列表（逗号或换行分隔）">
              <el-input
                v-model="form.admin_emails"
                type="textarea"
                :rows="3"
                placeholder="admin@example.com&#10;owner@example.com"
              />
            </el-form-item>
          </el-col>
          <el-col :xs="24" :md="12">
            <el-form-item label="管理员 OIDC Subject (sub) 列表（逗号或换行分隔）">
              <el-input
                v-model="form.admin_subjects"
                type="textarea"
                :rows="3"
                placeholder="例如：550e8400-e29b-41d4-a716-446655440000"
              />
            </el-form-item>
          </el-col>
        </el-row>

        <div class="form-actions">
          <el-button type="primary" size="large" :icon="Check" :loading="saving" native-type="submit">
            保存 OIDC 配置
          </el-button>
        </div>
      </el-form>
    </el-card>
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

.config-card {
  max-width: 920px;
}

.inline-row {
  display: flex;
  gap: 8px;
  width: 100%;
}

.discovery-details {
  font-size: 12px;
  line-height: 1.7;
  word-break: break-all;
}

.form-actions {
  margin-top: 8px;
  display: flex;
  justify-content: flex-end;
}
</style>
