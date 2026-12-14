pub use sea_orm_migration::prelude::*;

mod m20261213_000001_init_schema;
mod m20261213_000002_audio_content_hash;
mod m20261214_000003_oidc_and_admin;
mod m20261214_000004_oidc_rbac_scopes;
mod m20261214_000005_admin_password_lock;

pub struct Migrator;

#[async_trait::async_trait]
impl MigratorTrait for Migrator {
    fn migrations() -> Vec<Box<dyn MigrationTrait>> {
        vec![
            Box::new(m20261213_000001_init_schema::Migration),
            Box::new(m20261213_000002_audio_content_hash::Migration),
            Box::new(m20261214_000003_oidc_and_admin::Migration),
            Box::new(m20261214_000004_oidc_rbac_scopes::Migration),
            Box::new(m20261214_000005_admin_password_lock::Migration),
        ]
    }
}
