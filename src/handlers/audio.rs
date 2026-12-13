use crate::entities::audio_assets;
use crate::error::{AppError, AppResult};
use crate::state::AppState;
use actix_files::NamedFile;
use actix_web::{http::header, web, HttpRequest, HttpResponse};
use anyhow::Context;
use sea_orm::EntityTrait;

async fn stream_audio(
    req: HttpRequest,
    state: web::Data<AppState>,
    path: web::Path<i64>,
) -> AppResult<HttpResponse> {
    let asset_id = path.into_inner();
    let asset = audio_assets::Entity::find_by_id(asset_id)
        .one(&state.db)
        .await?
        .ok_or_else(|| AppError::NotFound("音频资源不存在".into()))?;

    // If an external CDN / Object Storage base URL is configured, redirect transparently
    if state.config.audio_public_base_url.is_some() {
        let target = state.config.build_audio_url(asset.id, &asset.storage_path);
        return Ok(HttpResponse::TemporaryRedirect()
            .insert_header((header::LOCATION, target))
            .finish());
    }

    let base_dir = state
        .config
        .data_dir
        .canonicalize()
        .with_context(|| format!("Failed to resolve DATA_DIR: {:?}", state.config.data_dir))?;
    let target_path = base_dir.join(&asset.storage_path).canonicalize().map_err(|_| {
        AppError::NotFound(format!("本地音频文件不存在: {}", asset.storage_path))
    })?;

    if !target_path.starts_with(&base_dir) {
        return Err(AppError::Forbidden("非法的音频文件路径".into()));
    }

    // NamedFile automatically supports HTTP Range / 206 Partial Content for instant seeking
    let named = NamedFile::open_async(&target_path)
        .await
        .with_context(|| format!("Failed to open audio file {:?}", target_path))?;

    let mut resp = named.into_response(&req);
    resp.headers_mut().insert(
        header::CACHE_CONTROL,
        header::HeaderValue::from_static("public, max-age=31536000, immutable"),
    );
    Ok(resp)
}

pub fn configure(cfg: &mut web::ServiceConfig) {
    cfg.service(web::scope("/audio").route("/{id}", web::get().to(stream_audio)));
}
