use sea_orm::entity::prelude::*;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Eq, DeriveEntityModel, Serialize, Deserialize)]
#[sea_orm(table_name = "oidc_configs")]
pub struct Model {
    #[sea_orm(primary_key, auto_increment = false)]
    pub id: i16,
    pub enabled: bool,
    pub provider_name: String,
    #[sea_orm(column_type = "Text")]
    pub issuer_url: String,
    pub client_id: String,
    #[serde(skip_serializing)]
    #[sea_orm(column_type = "Text")]
    pub client_secret: String,
    #[sea_orm(column_type = "Text")]
    pub redirect_uri: String,
    pub scopes: String,
    #[sea_orm(column_type = "Text")]
    pub resource: String,
    pub user_scope: String,
    pub admin_scope: String,
    pub sync_role_on_login: bool,
    pub disable_password_login_when_admin_exists: bool,
    pub auto_promote_first_user: bool,
    #[sea_orm(column_type = "Text")]
    pub admin_emails: String,
    #[sea_orm(column_type = "Text")]
    pub admin_subjects: String,
    pub updated_at: DateTimeWithTimeZone,
}

#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
pub enum Relation {}

impl ActiveModelBehavior for ActiveModel {}
