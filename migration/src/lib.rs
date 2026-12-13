pub use sea_orm_migration::prelude::*;

mod m20261213_000001_init_schema;
mod m20261213_000002_audio_content_hash;

pub struct Migrator;

#[async_trait::async_trait]
impl MigratorTrait for Migrator {
    fn migrations() -> Vec<Box<dyn MigrationTrait>> {
        vec![
            Box::new(m20261213_000001_init_schema::Migration),
            Box::new(m20261213_000002_audio_content_hash::Migration),
        ]
    }
}
