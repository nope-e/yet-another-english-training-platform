use sea_orm_migration::prelude::*;

#[derive(DeriveMigrationName)]
pub struct Migration;

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .get_connection()
            .execute_unprepared(
                r#"
                ALTER TABLE audio_assets
                    ADD COLUMN IF NOT EXISTS content_hash CHAR(64);

                CREATE UNIQUE INDEX IF NOT EXISTS uq_audio_assets_content_hash
                    ON audio_assets (content_hash)
                    WHERE content_hash IS NOT NULL;
                "#,
            )
            .await?;
        Ok(())
    }

    async fn down(&self, manager: &SchemaManager) -> Result<(), DbErr> {
        manager
            .get_connection()
            .execute_unprepared(
                r#"
                DROP INDEX IF EXISTS uq_audio_assets_content_hash;
                ALTER TABLE audio_assets
                    DROP COLUMN IF EXISTS content_hash;
                "#,
            )
            .await?;
        Ok(())
    }
}
