mod auth;
mod forum;
mod media;
mod profiles;
mod shop;
mod tools;

use crate::AppState;
use axum::{
    body::Bytes,
    extract::{Query, State},
    http::{HeaderMap, Method, StatusCode, Uri},
    response::Response,
};
use std::collections::HashMap;

pub async fn dispatch(
    State(state): State<AppState>,
    method: Method,
    uri: Uri,
    headers: HeaderMap,
    Query(query): Query<HashMap<String, String>>,
    body: Bytes,
) -> Response {
    let path = uri.path().trim_start_matches("/api").trim_matches('/');
    let parts: Vec<&str> = if path.is_empty() { vec![] } else { path.split('/').collect() };

    match parts.as_slice() {
        ["auth", rest @ ..] => auth::handle(&state, &method, rest, &headers, &body).await,
        ["me"] => profiles::me(&state, &method, &headers, &body).await,
        ["profiles", slug, action] => profiles::profile_action(&state, &method, slug, action, &body).await,
        ["profiles", slug] => profiles::public_profile(&state, slug, query.get("preview").is_some()).await,
        ["slugs", slug] => profiles::slug_available(&state, slug, &headers).await,
        ["directory", "stats"] => profiles::directory_stats(&state, &query).await,
        ["directory", "cards"] => profiles::directory_cards(&state, &query).await,
        ["badges", slug] => profiles::set_badges(&state, &method, slug, &headers, &body).await,
        ["forum", rest @ ..] => forum::handle(&state, &method, rest, &headers, &query, &body).await,
        ["messages"] => forum::anon_inbox(&state, &method, None, &headers, &body).await,
        ["messages", slug] => forum::anon_inbox(&state, &method, Some(slug), &headers, &body).await,
        ["uploads"] => media::upload(&state, &method, &headers, &query, body).await,
        ["songs"] => media::song_upload(&state, &method, &headers, &query, body).await,
        ["yt-meta"] => tools::yt_meta(&state, &query).await,
        ["spotify-meta"] => tools::spotify_meta(&state, &query).await,
        ["spotify-config"] => tools::spotify_config(),
        ["album-tracks"] => tools::album_tracks(&state, &query).await,
        ["lyrics"] => tools::lyrics(&state, &query).await,
        ["anilist"] => tools::anilist(&state, &query).await,
        ["market"] => shop::market(&state, &query).await,
        ["orders"] => shop::create_order(&state, &method, &body).await,
        ["order"] => shop::get_order(&state, &query).await,
        ["manage"] => shop::manage(&state, &method, &headers, &query, &body).await,
        ["payment-notify"] => shop::payment_notify(&state, &method, &headers, &body).await,
        _ => crate::err(StatusCode::NOT_FOUND, "Not supported"),
    }
}

pub fn bearer(headers: &HeaderMap) -> Option<String> {
    headers
        .get(axum::http::header::AUTHORIZATION)
        .and_then(|v| v.to_str().ok())
        .map(|v| v.trim_start_matches("Bearer ").trim().to_string())
        .filter(|v| !v.is_empty())
}

pub fn parse_json(body: &Bytes) -> serde_json::Value {
    serde_json::from_slice(body).unwrap_or(serde_json::json!({}))
}
