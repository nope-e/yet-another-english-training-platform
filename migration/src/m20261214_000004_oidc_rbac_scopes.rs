use sea_orm_migration::prelude::*;

#[derive(DeriveMigrationName)]
pub struct Migration;

const UP_SQL: &str = r#"
ALTER TABLE oidc_configs ADD COLUMN IF NOT EXISTS resource TEXT NOT NULL DEFAULT '';
ALTER TABLE oidc_configs ADD COLUMN IF NOT EXISTS user_scope VARCHAR(255) NOT NULL DEFAULT '';
ALTER TABLE oidc_configs ADD COLUMN IF NOT EXISTS admin_scope VARCHAR(255) NOT NULL DEFAULT '';
ALTER TABLE oidc_configs ADD COLUMN IF NOT EXISTS sync_role_on_login BOOLEAN NOT NULL DEFAULT true;
"#;

const DOWN_SQL: &str = r#"
ALTER TABLE oidc_configs DROP COLUMN IF EXISTS sync_role_on_login;
ALTER TABLE oidc_configs DROP COLUMN IF EXISTS admin_scope;
ALTER TABLE oidc_configs DROP COLUMN IF EXISTS user_scope;
ALTER TABLE oidc_configs DROP COLUMN IF EXISTS resource;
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
