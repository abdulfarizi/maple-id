use super::auth::user_from;
use crate::{err, json_status, AppState};
use axum::{
    body::Bytes,
    http::{HeaderMap, Method, StatusCode},
    response::Response,
};
use base64::Engine;
use mid_core::SUPABASE_URL;
use serde_json::json;
use std::collections::HashMap;
use std::io::Cursor;

pub async fn upload(state: &AppState, method: &Method, headers: &HeaderMap, query: &HashMap<String, String>, body: Bytes) -> Response {
    if method != Method::POST {
        return err(StatusCode::METHOD_NOT_ALLOWED, "Method not allowed.");
    }
    let kind = query.get("kind").map(String::as_str).unwrap_or("");
    if kind.starts_with("forum-") {
        return forum_upload(state, headers, kind, headers.get("content-type").and_then(|v| v.to_str().ok()).unwrap_or(""), body).await;
    }
    let product = kind == "product";
    match shrink(&body, if product { 420 } else { 720 }, if product { 45_000 } else { 140_000 }) {
        Ok(url) => json_status(StatusCode::OK, json!({"url": url})),
        Err(msg) => err(StatusCode::BAD_REQUEST, msg),
    }
}

async fn forum_upload(state: &AppState, headers: &HeaderMap, kind: &str, content_type: &str, body: Bytes) -> Response {
    let (token, uid, _, _) = match user_from(state, headers).await {
        Ok(v) => v,
        Err(r) => return r,
    };
    if body.is_empty() {
        return err(StatusCode::BAD_REQUEST, "That file is empty.");
    }
    let mime = content_type.split(';').next().unwrap_or("").trim().to_lowercase();
    let ext = match mime.as_str() {
        "image/jpeg" => "jpg",
        "image/png" => "png",
        "image/gif" => "gif",
        "image/webp" => "webp",
        "video/mp4" => "mp4",
        "video/webm" => "webm",
        "video/quicktime" => "mov",
        "audio/webm" => "webm",
        "audio/ogg" => "ogg",
        "audio/mp4" | "audio/x-m4a" => "m4a",
        "audio/mpeg" => "mp3",
        "audio/wav" => "wav",
        "audio/aac" => "aac",
        _ => return err(StatusCode::BAD_REQUEST, "This file type is not supported."),
    };
    let expect = match kind {
        "forum-img" => "image",
        "forum-vid" => "video",
        "forum-aud" => "audio",
        _ => return err(StatusCode::BAD_REQUEST, "Unknown upload."),
    };
    if !mime.starts_with(expect) {
        return err(StatusCode::BAD_REQUEST, "This file type is not supported.");
    }
    let cap = match expect {
        "image" => 3,
        "video" => 25,
        _ => 8,
    };
    if body.len() > cap * 1024 * 1024 {
        return err(StatusCode::PAYLOAD_TOO_LARGE, "That file is too big.");
    }
    let path = format!("{uid}/{}-{}.{}", chrono::Utc::now().timestamp_millis(), &uuid::Uuid::new_v4().to_string()[..8], ext);
    let url = format!("{SUPABASE_URL}/storage/v1/object/forum-media/{path}");
    let res = state.sb.http.post(url)
        .header("apikey", state.sb.anon_key())
        .header("authorization", format!("Bearer {token}"))
        .header("content-type", mime)
        .header("cache-control", "31536000")
        .header("x-upsert", "false")
        .body(body)
        .send()
        .await;
    match res {
        Ok(r) if r.status().is_success() => json_status(StatusCode::OK, json!({"url": format!("{SUPABASE_URL}/storage/v1/object/public/forum-media/{path}")})),
        Ok(_) => err(StatusCode::BAD_GATEWAY, "Upload failed. Please try again."),
        Err(_) => err(StatusCode::SERVICE_UNAVAILABLE, "No connection. Check your internet and try again."),
    }
}

pub async fn song_upload(state: &AppState, method: &Method, headers: &HeaderMap, query: &HashMap<String, String>, body: Bytes) -> Response {
    if method != Method::POST {
        return err(StatusCode::METHOD_NOT_ALLOWED, "Method not allowed.");
    }
    let (token, uid, _, _) = match user_from(state, headers).await {
        Ok(v) => v,
        Err(r) => return r,
    };
    if body.is_empty() || body.len() > 18 * 1024 * 1024 {
        return err(StatusCode::BAD_REQUEST, "Choose a song under 18 MB.");
    }
    let mime = headers.get("content-type").and_then(|v| v.to_str().ok()).unwrap_or("audio/mpeg").split(';').next().unwrap_or("audio/mpeg");
    let ext = query.get("ext").map(String::as_str).unwrap_or("mp3");
    let ext = if ["mp3", "m4a", "aac", "ogg", "wav", "flac", "webm"].contains(&ext) { ext } else { "mp3" };
    let name = format!("{:x}", chrono::Utc::now().timestamp_millis());
    let name = format!("{name}{}", &uuid::Uuid::new_v4().simple().to_string()[..8]);
    let path = format!("{uid}/{name}.{ext}");
    let url = format!("{SUPABASE_URL}/storage/v1/object/song-media/{path}");
    let res = state.sb.http.post(&url)
        .header("apikey", state.sb.anon_key())
        .header("authorization", format!("Bearer {token}"))
        .header("content-type", mime)
        .body(body)
        .send()
        .await;
    match res {
        Ok(r) if r.status().is_success() => json_status(StatusCode::OK, json!({"url": format!("{SUPABASE_URL}/storage/v1/object/public/song-media/{path}")})),
        _ => err(StatusCode::BAD_GATEWAY, "Song upload failed. Run supabase_songs.sql if this is the first upload."),
    }
}

fn shrink(bytes: &[u8], max_side: u32, max_chars: usize) -> Result<String, &'static str> {
    let img = image::load_from_memory(bytes).map_err(|_| "Upload failed. Try a different image.")?;
    let img = img.resize(max_side, max_side, image::imageops::FilterType::Triangle);
    let mut quality = 82u8;
    loop {
        let mut buf = Cursor::new(Vec::new());
        let mut encoder = image::codecs::jpeg::JpegEncoder::new_with_quality(&mut buf, quality);
        encoder.encode_image(&img.to_rgb8()).map_err(|_| "Upload failed. Try a different image.")?;
        let b64 = base64::engine::general_purpose::STANDARD.encode(buf.into_inner());
        let url = format!("data:image/jpeg;base64,{b64}");
        if url.len() <= max_chars || quality <= 40 {
            return Ok(url);
        }
        quality = quality.saturating_sub(10);
    }
}
