use sea_orm_migration::prelude::*;

#[derive(DeriveMigrationName)]
pub struct Migration;

const UP_SQL: &str = r#"
-- 1. Migrate users table to OIDC-based identity (remove local password_hash)
ALTER TABLE users DROP COLUMN IF EXISTS password_hash;
ALTER TABLE users ADD COLUMN IF NOT EXISTS oidc_issuer TEXT;
ALTER TABLE users ADD COLUMN IF NOT EXISTS oidc_sub VARCHAR(255);
ALTER TABLE users ADD COLUMN IF NOT EXISTS display_name VARCHAR(128);
ALTER TABLE users ADD COLUMN IF NOT EXISTS avatar_url TEXT;
ALTER TABLE users ADD COLUMN IF NOT EXISTS last_login_at TIMESTAMPTZ;

CREATE UNIQUE INDEX IF NOT EXISTS uq_users_oidc_identity
    ON users (oidc_issuer, oidc_sub)
    WHERE oidc_issuer IS NOT NULL AND oidc_sub IS NOT NULL;

-- 2. Single-row OIDC configuration table managed via Admin Console
CREATE TABLE IF NOT EXISTS oidc_configs (
    id                      SMALLINT PRIMARY KEY DEFAULT 1 CHECK (id = 1),
    enabled                 BOOLEAN NOT NULL DEFAULT false,
    provider_name           VARCHAR(100) NOT NULL DEFAULT 'OIDC 单点登录',
    issuer_url              TEXT NOT NULL DEFAULT '',
    client_id               VARCHAR(255) NOT NULL DEFAULT '',
    client_secret           TEXT NOT NULL DEFAULT '',
    redirect_uri            TEXT NOT NULL DEFAULT '',
    scopes                  VARCHAR(500) NOT NULL DEFAULT 'openid profile email',
    auto_promote_first_user BOOLEAN NOT NULL DEFAULT true,
    admin_emails            TEXT NOT NULL DEFAULT '',
    admin_subjects          TEXT NOT NULL DEFAULT '',
    updated_at              TIMESTAMPTZ NOT NULL DEFAULT now()
);

DROP TRIGGER IF EXISTS trg_oidc_configs_updated_at ON oidc_configs;
CREATE TRIGGER trg_oidc_configs_updated_at
    BEFORE UPDATE ON oidc_configs
    FOR EACH ROW EXECUTE FUNCTION trigger_set_updated_at();

INSERT INTO oidc_configs (id) VALUES (1) ON CONFLICT (id) DO NOTHING;
"#;

const DOWN_SQL: &str = r#"
DROP TABLE IF EXISTS oidc_configs CASCADE;

DROP INDEX IF EXISTS uq_users_oidc_identity;
ALTER TABLE users DROP COLUMN IF EXISTS last_login_at;
ALTER TABLE users DROP COLUMN IF EXISTS avatar_url;
ALTER TABLE users DROP COLUMN IF EXISTS display_name;
ALTER TABLE users DROP COLUMN IF EXISTS oidc_sub;
ALTER TABLE users DROP COLUMN IF EXISTS oidc_issuer;
ALTER TABLE users ADD COLUMN IF NOT EXISTS password_hash TEXT NOT NULL DEFAULT '';
"#;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager.get_connection().execute_unprepared(UP_SQL).await?;
        Ok(())
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .get_connection()
            .execute_unprepared(DOWN_SQL)
            .await?;
        Ok(())
    }
}
