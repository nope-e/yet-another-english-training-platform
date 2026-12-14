use sea_orm_migration::prelude::*;

#[derive(DeriveMigrationName)]
pub struct Migration;

const UP_SQL: &str = r#"
ALTER TABLE oidc_configs
    ADD COLUMN IF NOT EXISTS disable_password_login_when_admin_exists BOOLEAN NOT NULL DEFAULT true;
"#;

const DOWN_SQL: &str = r#"
ALTER TABLE oidc_configs
    DROP COLUMN IF EXISTS disable_password_login_when_admin_exists;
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
