use super::{auth::user_from, bearer, parse_json};
use crate::{err, json_status, AppState};
use axum::{
    body::Bytes,
    http::{HeaderMap, Method, StatusCode},
    response::Response,
};
use mid_core::{
    clean_profile, default_maple, default_new, norm_slug, pack_profile, slug_problem, unpack_row, EDITABLE,
};
use serde_json::{json, Map, Value};
use std::collections::HashMap;

pub async fn public_profile(state: &AppState, slug: &str, preview: bool) -> Response {
    let slug = norm_slug(slug);
    let res = match state.sb.get(&format!("/rest/v1/profiles?select=*&slug=eq.{}", enc(&slug)), None).await {
        Ok(r) => r,
        Err(_) => return err(StatusCode::SERVICE_UNAVAILABLE, "Could not load this profile."),
    };
    if !res.status().is_success() {
        return err(StatusCode::SERVICE_UNAVAILABLE, "Could not load this profile.");
    }
    let rows = state.sb.json_or_empty(res).await;
    let row = rows.as_array().and_then(|a| a.first()).cloned();
    let mut profile = if let Some(row) = row {
        unpack_row(&row)
    } else if slug == "maple" {
        let mut data = default_maple();
        data.insert("slug".into(), json!("maple"));
        mid_core::Profile { data }
    } else {
        return err(StatusCode::NOT_FOUND, "Not found");
    };
    let stats = if preview {
        fetch_stats(state, &slug).await
    } else {
        rpc_stats(state, "bump_visit", json!({"p_slug": slug})).await.or(fetch_stats(state, &slug).await)
    };
    attach_stats(&mut profile.data, stats);
    let badges = badges_for(state, &slug).await;
    profile.data.insert("badges".into(), badges);
    json_status(StatusCode::OK, Value::Object(profile.data))
}

pub async fn profile_action(state: &AppState, method: &Method, slug: &str, action: &str, body: &Bytes) -> Response {
    if method != Method::POST {
        return err(StatusCode::METHOD_NOT_ALLOWED, "Method not allowed.");
    }
    let slug = norm_slug(slug);
    let stats = if action == "like" {
        rpc_stats(state, "bump_like", json!({"p_slug": slug})).await
    } else if action == "react" {
        let key = parse_json(body).get("reaction").and_then(Value::as_str).unwrap_or("").to_string();
        rpc_stats(state, "bump_reaction", json!({"p_slug": slug, "p_key": key})).await
    } else {
        return err(StatusCode::NOT_FOUND, "Not supported");
    };
    match stats {
        Some(s) => json_status(StatusCode::OK, json!({"likes": s.get("likes"), "visits": s.get("visits"), "reactions": s.get("reactions").cloned().unwrap_or(json!({}))})),
        None => err(StatusCode::BAD_REQUEST, "Could not save that. Please try again."),
    }
}

pub async fn me(state: &AppState, method: &Method, headers: &HeaderMap, body: &Bytes) -> Response {
    let (token, uid, _email, owner) = match user_from(state, headers).await {
        Ok(v) => v,
        Err(r) => return r,
    };
    let existing = own_row(state, &uid, &token).await;
    if method != Method::PUT {
        let Some(row) = existing else {
            if owner {
                let mut data = default_maple();
                data.insert("id".into(), json!(uid));
                data.insert("slug".into(), json!("maple"));
                return json_status(StatusCode::OK, json!({"profile": Value::Object(data)}));
            }
            return json_status(StatusCode::OK, json!({"profile": null}));
        };
        let mut profile = unpack_row(&row);
        let slug_owned = profile.slug();
        attach_stats(&mut profile.data, fetch_stats(state, &slug_owned).await);
        profile.data.insert("badges".into(), badges_for(state, &profile.slug()).await);
        return json_status(StatusCode::OK, json!({"profile": Value::Object(profile.data)}));
    }

    let body = parse_json(body);
    let (slug, mut current, existed) = if let Some(row) = existing {
        let slug = row.get("slug").and_then(Value::as_str).unwrap_or("").to_string();
        (slug, unpack_row(&row).data, true)
    } else {
        let slug = if owner { "maple".into() } else { norm_slug(body.get("slug").and_then(Value::as_str).unwrap_or("")) };
        if let Some(problem) = slug_problem(&slug, owner) {
            return err(StatusCode::BAD_REQUEST, &problem);
        }
        let mut data = if slug == "maple" { default_maple() } else { default_new() };
        data.insert("slug".into(), json!(slug.clone()));
        (slug, data, false)
    };

    if let Some(obj) = body.as_object() {
        for key in EDITABLE {
            if let Some(v) = obj.get(*key) {
                current.insert((*key).into(), v.clone());
            }
        }
    }
    clean_profile(&mut current);
    for key in ["avatar", "banner"] {
        let v = current.get(key).and_then(Value::as_str).unwrap_or("").trim().to_string();
        if !v.is_empty() && (v.len() > 600_000 || !(v.starts_with("https://") || v.starts_with("http://") || v.starts_with("data:image/"))) {
            return err(StatusCode::BAD_REQUEST, if key == "avatar" { "Avatar must be a full https:// link or an uploaded image" } else { "Banner must be a full https:// link or an uploaded image" });
        }
        current.insert(key.into(), json!(v));
    }
    if !existed {
        let n = if slug == "maple" { 1 } else { next_card_no(state).await };
        if n > 0 {
            current.insert("cardNo".into(), json!(n));
        }
    }
    let packed = pack_profile(&slug, &current);
    if packed.len() > 1_500_000 {
        return err(StatusCode::BAD_REQUEST, "Your card is too large. Remove a few product photos and try again.");
    }
    let res = if existed {
        state.sb.call(reqwest::Method::PATCH, &format!("/rest/v1/profiles?id=eq.{uid}"), Some(&token), Some(json!({"name": packed})), &[("Prefer", "return=representation")], false).await
    } else {
        state.sb.call(reqwest::Method::POST, "/rest/v1/profiles", Some(&token), Some(json!({"id": uid, "slug": slug, "name": packed})), &[("Prefer", "return=representation")], false).await
    };
    match res {
        Ok(r) if r.status().is_success() => {
            let rows = state.sb.json_or_empty(r).await;
            let Some(row) = rows.as_array().and_then(|a| a.first()) else {
                return err(StatusCode::FORBIDDEN, "Not allowed to edit this profile.");
            };
            let mut profile = unpack_row(row);
            attach_stats(&mut profile.data, fetch_stats(state, &slug).await);
            profile.data.insert("badges".into(), badges_for(state, &slug).await);
            json_status(StatusCode::OK, json!({"profile": Value::Object(profile.data)}))
        }
        Ok(r) => {
            let status = r.status().as_u16();
            let d = state.sb.json_or_empty(r).await;
            if status == 409 || d.get("code").and_then(Value::as_str) == Some("23505") {
                return err(StatusCode::CONFLICT, "That link was taken. Choose another.");
            }
            err(StatusCode::BAD_REQUEST, d.get("message").and_then(Value::as_str).unwrap_or("Could not save. Please try again."))
        }
        Err(_) => err(StatusCode::SERVICE_UNAVAILABLE, "Connection failed. Please try again."),
    }
}

pub async fn slug_available(state: &AppState, slug: &str, headers: &HeaderMap) -> Response {
    let slug = norm_slug(slug);
    let owner = if let Some(token) = bearer(headers) {
        user_from_token(state, &token).await.map(|u| u.2).unwrap_or(false)
    } else {
        false
    };
    if let Some(problem) = slug_problem(&slug, owner) {
        return json_status(StatusCode::OK, json!({"available": false, "reason": problem}));
    }
    let taken = match state.sb.get(&format!("/rest/v1/profiles?select=id&slug=eq.{}", enc(&slug)), None).await {
        Ok(r) if r.status().is_success() => state.sb.json_or_empty(r).await.as_array().map(|a| !a.is_empty()).unwrap_or(false),
        _ => false,
    };
    if taken {
        json_status(StatusCode::OK, json!({"available": false, "reason": "Already claimed. Choose another."}))
    } else {
        json_status(StatusCode::OK, json!({"available": true, "reason": null}))
    }
}

pub async fn directory_stats(state: &AppState, query: &HashMap<String, String>) -> Response {
    let sort = if query.get("sort").map(String::as_str) == Some("likes") { "likes" } else { "visits" };
    let limit = query.get("limit").and_then(|s| s.parse::<i64>().ok()).unwrap_or(10).clamp(1, 30);
    let offset = query.get("offset").and_then(|s| s.parse::<i64>().ok()).unwrap_or(0).clamp(0, 5000);
    let q: String = query.get("q").cloned().unwrap_or_default().chars().filter(|c| c.is_alphanumeric() || " .-".contains(*c)).take(30).collect();
    let mut filter = String::new();
    if !q.trim().is_empty() {
        let path = format!("/rest/v1/profiles?select=slug&or=(slug.ilike.*{0}*,name.ilike.*{0}*)&limit=60", enc(q.trim()));
        if let Ok(r) = state.sb.get(&path, None).await {
            let rows = state.sb.json_or_empty(r).await;
            let slugs: Vec<String> = rows.as_array().cloned().unwrap_or_default().into_iter().filter_map(|x| x.get("slug").and_then(Value::as_str).map(|s| s.to_string())).collect();
            if slugs.is_empty() {
                return json_status(StatusCode::OK, json!({"rows": [], "total": 0}));
            }
            filter = format!("&slug=in.({})", slugs.join(","));
        }
    }
    let path = format!("/rest/v1/profile_stats?select=slug,visits,likes&order={sort}.desc.nullslast,slug.asc&limit={limit}&offset={offset}{filter}");
    match state.sb.call(reqwest::Method::GET, &path, None, None, &[("Prefer", "count=exact")], false).await {
        Ok(r) if r.status().is_success() => {
            let total = r.headers().get("content-range").and_then(|v| v.to_str().ok()).and_then(|s| s.rsplit('/').next()).and_then(|s| s.parse::<i64>().ok()).unwrap_or(0);
            let rows = state.sb.json_or_empty(r).await;
            json_status(StatusCode::OK, json!({"rows": rows, "total": total}))
        }
        _ => err(StatusCode::SERVICE_UNAVAILABLE, "Could not load the list."),
    }
}

pub async fn directory_cards(state: &AppState, query: &HashMap<String, String>) -> Response {
    let slugs: Vec<String> = query.get("slugs").cloned().unwrap_or_default().split(',').map(norm_slug).filter(|s| !s.is_empty()).take(12).collect();
    if slugs.is_empty() {
        return json_status(StatusCode::OK, json!({"cards": {}}));
    }
    let path = format!("/rest/v1/profiles?select=id,slug,name&slug=in.({})", slugs.join(","));
    let Ok(r) = state.sb.get(&path, None).await else {
        return err(StatusCode::SERVICE_UNAVAILABLE, "Could not load the list.");
    };
    let rows = state.sb.json_or_empty(r).await;
    let mut cards = Map::new();
    for row in rows.as_array().cloned().unwrap_or_default() {
        let p = unpack_row(&row);
        if p.data.get("listed").and_then(Value::as_bool) == Some(false) {
            continue;
        }
        let slug = p.slug();
        cards.insert(slug.clone(), json!({
            "slug": slug,
            "name": p.name(),
            "role": p.str("role"),
            "city": p.str("city"),
            "country": p.str("country"),
            "theme": p.str("theme"),
            "avatar": p.str("avatar"),
        }));
    }
    json_status(StatusCode::OK, json!({"cards": cards}))
}

pub async fn set_badges(state: &AppState, method: &Method, slug: &str, headers: &HeaderMap, body: &Bytes) -> Response {
    if method != Method::POST {
        return err(StatusCode::METHOD_NOT_ALLOWED, "Method not allowed.");
    }
    let (token, _uid, _email, owner) = match user_from(state, headers).await {
        Ok(v) => v,
        Err(r) => return r,
    };
    if !owner {
        return err(StatusCode::FORBIDDEN, "Only the site owner can change badges.");
    }
    let slug = norm_slug(slug);
    let b = parse_json(body);
    let next = json!({
        "slug": slug,
        "verified": b.get("verified").and_then(Value::as_bool).unwrap_or(false),
        "crown": b.get("crown").and_then(Value::as_bool).unwrap_or(false),
        "music_artist": b.get("musicArtist").and_then(Value::as_bool).unwrap_or(false),
        "seller": b.get("seller").and_then(Value::as_bool).unwrap_or(false),
        "updated_at": chrono::Utc::now().to_rfc3339(),
    });
    match state.sb.call(reqwest::Method::POST, "/rest/v1/profile_badges?on_conflict=slug", Some(&token), Some(next.clone()), &[("Prefer", "resolution=merge-duplicates,return=representation")], false).await {
        Ok(r) if r.status().is_success() => json_status(StatusCode::OK, json!({
            "verified": next["verified"], "crown": next["crown"], "musicArtist": next["music_artist"], "seller": next["seller"]
        })),
        _ => err(StatusCode::BAD_REQUEST, "Could not save. Run supabase_badges.sql first."),
    }
}

async fn own_row(state: &AppState, uid: &str, token: &str) -> Option<Value> {
    let r = state.sb.get(&format!("/rest/v1/profiles?select=*&id=eq.{uid}"), Some(token)).await.ok()?;
    if !r.status().is_success() {
        return None;
    }
    state.sb.json_or_empty(r).await.as_array().and_then(|a| a.first()).cloned()
}

async fn fetch_stats(state: &AppState, slug: &str) -> Option<Value> {
    let r = state.sb.get(&format!("/rest/v1/profile_stats?select=*&slug=eq.{}", enc(slug)), None).await.ok()?;
    if !r.status().is_success() {
        return None;
    }
    state.sb.json_or_empty(r).await.as_array().and_then(|a| a.first()).cloned()
}

async fn rpc_stats(state: &AppState, name: &str, args: Value) -> Option<Value> {
    let r = state.sb.call(reqwest::Method::POST, &format!("/rest/v1/rpc/{name}"), None, Some(args), &[], false).await.ok()?;
    if !r.status().is_success() {
        return None;
    }
    let mut d = state.sb.json_or_empty(r).await;
    if let Some(first) = d.as_array().and_then(|a| a.first()).cloned() {
        d = first;
    }
    if d.get("slug").is_some() { Some(d) } else { None }
}

async fn badges_for(state: &AppState, slug: &str) -> Value {
    let r = state.sb.get(&format!("/rest/v1/profile_badges?select=verified,crown,music_artist,seller&slug=eq.{}", enc(slug)), None).await;
    let row = match r {
        Ok(res) if res.status().is_success() => state.sb.json_or_empty(res).await.as_array().and_then(|a| a.first()).cloned().unwrap_or(json!({})),
        _ => json!({}),
    };
    json!({
        "verified": row.get("verified").and_then(Value::as_bool).unwrap_or(false),
        "crown": row.get("crown").and_then(Value::as_bool).unwrap_or(false),
        "musicArtist": row.get("music_artist").and_then(Value::as_bool).unwrap_or(false),
        "seller": row.get("seller").and_then(Value::as_bool).unwrap_or(false),
    })
}

fn attach_stats(data: &mut Map<String, Value>, stats: Option<Value>) {
    let stats = stats.unwrap_or(json!({}));
    data.insert("visits".into(), stats.get("visits").cloned().unwrap_or(json!(0)));
    data.insert("likes".into(), stats.get("likes").cloned().unwrap_or(json!(0)));
    data.insert("reactions".into(), stats.get("reactions").cloned().unwrap_or(json!({})));
}

async fn next_card_no(state: &AppState) -> i64 {
    match state.sb.call(reqwest::Method::GET, "/rest/v1/profiles?select=id&limit=1", None, None, &[("Prefer", "count=exact")], false).await {
        Ok(r) => r.headers().get("content-range").and_then(|v| v.to_str().ok()).and_then(|s| s.rsplit('/').next()).and_then(|s| s.parse::<i64>().ok()).unwrap_or(0) + 1,
        Err(_) => 0,
    }
}

async fn user_from_token(state: &AppState, token: &str) -> Option<(String, String, bool)> {
    let r = state.sb.call(reqwest::Method::GET, "/auth/v1/user", Some(token), None, &[], false).await.ok()?;
    if !r.status().is_success() {
        return None;
    }
    let u = state.sb.json_or_empty(r).await;
    let email = u.get("email").and_then(Value::as_str).unwrap_or("").to_string();
    Some((u.get("id").and_then(Value::as_str)?.to_string(), email.clone(), mid_core::is_owner_email(&email)))
}

fn enc(s: &str) -> String {
    url::form_urlencoded::byte_serialize(s.as_bytes()).collect()
}
