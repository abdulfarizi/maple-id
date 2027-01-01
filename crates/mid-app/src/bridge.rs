//! Talks to Supabase directly. The live Vercel site has no Rust API process,
//! so login, cards, and the feed have to use the same database the old site used.

use crate::api::ApiError;
use crate::store::Session;
use mid_core::{
    clean_profile, default_maple, default_new, is_owner_email, norm_slug, pack_profile, slug_problem,
    unpack_row, SUPABASE_KEY, SUPABASE_URL,
};
use serde_json::{json, Map, Value};

fn err(message: impl Into<String>) -> ApiError {
    ApiError { message: message.into() }
}

fn enc(value: &str) -> String {
    url::form_urlencoded::byte_serialize(value.as_bytes()).collect()
}

async fn sb(method: reqwest::Method, path: &str, token: Option<&str>, body: Option<Value>, prefer: Option<&str>) -> Result<(u16, Value), ApiError> {
    let client = reqwest::Client::new();
    let mut req = client
        .request(method, format!("{SUPABASE_URL}{path}"))
        .header("apikey", SUPABASE_KEY)
        .header("authorization", format!("Bearer {}", token.unwrap_or(SUPABASE_KEY)))
        .header("content-type", "application/json");
    if let Some(prefer) = prefer {
        req = req.header("prefer", prefer);
    }
    if let Some(body) = body {
        req = req.json(&body);
    }
    let res = req.send().await.map_err(|_| err("Could not reach the database. Check your connection."))?;
    let status = res.status().as_u16();
    let data = res.json::<Value>().await.unwrap_or(Value::Null);
    Ok((status, data))
}

fn fail(status: u16, data: &Value, fallback: &str) -> ApiError {
    let message = data
        .get("msg")
        .or(data.get("error_description"))
        .or(data.get("message"))
        .or(data.get("error"))
        .and_then(Value::as_str)
        .unwrap_or(fallback);
    let _ = status;
    err(message)
}

pub async fn handle(method: &str, path: &str, session: Option<&Session>, body: Option<Value>) -> Result<Value, ApiError> {
    let (route, query) = split(path);
    let token = session.map(|s| s.access_token.as_str());
    match (method, route.as_str()) {
        ("POST", "/api/auth/login") => login(body.unwrap_or(json!({}))).await,
        ("POST", "/api/auth/signup") => signup(body.unwrap_or(json!({}))).await,
        ("POST", "/api/auth/recover") => recover(body.unwrap_or(json!({}))).await,
        ("POST", "/api/auth/logout") => Ok(json!({})),
        ("GET", "/api/auth/google") => Ok(json!({
            "url": format!("{SUPABASE_URL}/auth/v1/authorize?provider=google&redirect_to={}", enc("https://www.m-id.site/"))
        })),
        ("GET", "/api/me") => me_get(session).await,
        ("PUT", "/api/me") => me_put(session, body.unwrap_or(json!({}))).await,
        ("GET", path) if path.starts_with("/api/profiles/") && path.matches('/').count() == 3 => {
            profile_get(path.trim_start_matches("/api/profiles/")).await
        }
        ("POST", path) if path.starts_with("/api/profiles/") && path.ends_with("/like") => {
            let slug = path.trim_start_matches("/api/profiles/").trim_end_matches("/like");
            rpc("bump_like", json!({"p_slug": slug})).await
        }
        ("POST", path) if path.starts_with("/api/profiles/") && path.ends_with("/react") => {
            let slug = path.trim_start_matches("/api/profiles/").trim_end_matches("/react");
            let key = body.unwrap_or(json!({})).get("reaction").and_then(Value::as_str).unwrap_or("").to_string();
            rpc("bump_reaction", json!({"p_slug": slug, "p_key": key})).await
        }
        ("GET", path) if path.starts_with("/api/slugs/") => slug_check(path.trim_start_matches("/api/slugs/"), session).await,
        ("GET", "/api/directory/stats") => directory_stats(&query).await,
        ("GET", "/api/directory/cards") => directory_cards(&query).await,
        ("GET", "/api/forum/posts") => forum_posts(token, &query).await,
        ("GET", "/api/forum/avatars") => forum_avatars(token, &query).await,
        ("POST", "/api/forum/posts") => forum_create(session, body.unwrap_or(json!({}))).await,
        ("GET", path) if path.starts_with("/api/forum/posts/") && path.ends_with("/comments") => {
            let id = path.trim_start_matches("/api/forum/posts/").trim_end_matches("/comments");
            forum_comments(token, id).await
        }
        ("POST", path) if path.starts_with("/api/forum/posts/") && path.ends_with("/comments") => {
            let id = path.trim_start_matches("/api/forum/posts/").trim_end_matches("/comments");
            forum_comment(session, id, body.unwrap_or(json!({}))).await
        }
        ("POST", path) if path.starts_with("/api/forum/posts/") && path.ends_with("/like") => {
            let id = path.trim_start_matches("/api/forum/posts/").trim_end_matches("/like");
            forum_like(session, id, true).await
        }
        ("DELETE", path) if path.starts_with("/api/forum/posts/") && path.ends_with("/like") => {
            let id = path.trim_start_matches("/api/forum/posts/").trim_end_matches("/like");
            forum_like(session, id, false).await
        }
        ("GET", "/api/groups") => groups(session).await,
        ("POST", "/api/groups") => group_create(session, body.unwrap_or(json!({}))).await,
        ("GET", path) if path.starts_with("/api/groups/") && path.ends_with("/messages") => {
            group_messages(session, path.trim_start_matches("/api/groups/").trim_end_matches("/messages")).await
        }
        ("POST", path) if path.starts_with("/api/groups/") && path.ends_with("/messages") => {
            group_send(session, path.trim_start_matches("/api/groups/").trim_end_matches("/messages"), body.unwrap_or(json!({}))).await
        }
        ("GET", "/api/forum/dms") => dms(session).await,
        ("GET", path) if path.starts_with("/api/forum/dms/") => dm_thread(session, path.trim_start_matches("/api/forum/dms/")).await,
        ("POST", path) if path.starts_with("/api/forum/dms/") => dm_send(session, path.trim_start_matches("/api/forum/dms/"), body.unwrap_or(json!({}))).await,
        ("GET", "/api/forum/notifications") => notifications(session).await,
        ("POST", "/api/forum/notifications/read") => mark_read(session).await,
        ("GET", "/api/messages") => anon_list(session).await,
        ("POST", path) if path.starts_with("/api/messages/") => anon_send(path.trim_start_matches("/api/messages/"), body.unwrap_or(json!({}))).await,
        ("GET", "/api/market") => market(&query).await,
        ("GET", "/api/yt-meta") => link_meta(&q(&query, "url").to_string(), false).await,
        ("GET", "/api/spotify-meta") => link_meta(&q(&query, "url").to_string(), true).await,
        ("GET", "/api/anilist") => anilist(&q(&query, "q").to_string()).await,
        ("GET", "/api/album-tracks") => album_tracks(&q(&query, "url").to_string()).await,
        _ => Err(err("This action needs the M-ID server. Login, cards, and the feed work without it.")),
    }
}

fn split(path: &str) -> (String, Vec<(String, String)>) {
    let mut parts = path.splitn(2, '?');
    let route = parts.next().unwrap_or("").to_string();
    let query = parts.next().unwrap_or("");
    let pairs = url::form_urlencoded::parse(query.as_bytes()).map(|(k, v)| (k.into_owned(), v.into_owned())).collect();
    (route, pairs)
}

fn q<'a>(query: &'a [(String, String)], key: &str) -> &'a str {
    query.iter().find(|(k, _)| k == key).map(|(_, v)| v.as_str()).unwrap_or("")
}

async fn login(body: Value) -> Result<Value, ApiError> {
    let email = body.get("email").and_then(Value::as_str).unwrap_or("").trim().to_lowercase();
    let password = body.get("password").and_then(Value::as_str).unwrap_or("");
    if email.is_empty() || password.is_empty() {
        return Err(err("Enter your email and password."));
    }
    let (status, data) = sb(reqwest::Method::POST, "/auth/v1/token?grant_type=password", None, Some(json!({"email": email, "password": password})), None).await?;
    if status >= 400 {
        return Err(fail(status, &data, "Login failed. Check the email and password."));
    }
    Ok(data)
}

async fn signup(body: Value) -> Result<Value, ApiError> {
    let email = body.get("email").and_then(Value::as_str).unwrap_or("").trim().to_lowercase();
    let password = body.get("password").and_then(Value::as_str).unwrap_or("");
    let name = body.get("name").and_then(Value::as_str).unwrap_or("").trim().to_string();
    let slug = if is_owner_email(&email) { "maple".to_string() } else { norm_slug(body.get("slug").and_then(Value::as_str).unwrap_or("")) };
    if password.len() < 6 {
        return Err(err("Use a password with at least 6 characters."));
    }
    if !is_owner_email(&email) {
        if let Some(problem) = slug_problem(&slug, false) {
            return Err(err(problem));
        }
        let (status, rows) = sb(reqwest::Method::GET, &format!("/rest/v1/profiles?select=id&slug=eq.{}", enc(&slug)), None, None, None).await?;
        if status < 400 && rows.as_array().map(|a| !a.is_empty()).unwrap_or(false) {
            return Err(err("Already claimed. Choose another."));
        }
    }
    let (status, data) = sb(
        reqwest::Method::POST,
        "/auth/v1/signup",
        None,
        Some(json!({"email": email, "password": password, "data": {"full_name": name, "digital_slug": slug}})),
        None,
    ).await?;
    if status >= 400 {
        return Err(fail(status, &data, "Sign-up failed. Please try again."));
    }
    Ok(data)
}

async fn recover(body: Value) -> Result<Value, ApiError> {
    let email = body.get("email").and_then(Value::as_str).unwrap_or("").trim().to_lowercase();
    let _ = sb(reqwest::Method::POST, &format!("/auth/v1/recover?redirect_to={}", enc("https://www.m-id.site/")), None, Some(json!({"email": email})), None).await?;
    Ok(json!({}))
}

async fn user_id(session: Option<&Session>) -> Result<(String, String, bool), ApiError> {
    let session = session.ok_or_else(|| err("Please log in."))?;
    let (status, user) = sb(reqwest::Method::GET, "/auth/v1/user", Some(&session.access_token), None, None).await?;
    if status >= 400 {
        return Err(err("Your login has expired. Please log in again."));
    }
    let id = user.get("id").and_then(Value::as_str).unwrap_or("").to_string();
    let email = user.get("email").and_then(Value::as_str).unwrap_or("").to_lowercase();
    if id.is_empty() {
        return Err(err("Please log in."));
    }
    Ok((id, email.clone(), is_owner_email(&email)))
}

async fn me_get(session: Option<&Session>) -> Result<Value, ApiError> {
    let (uid, _email, owner) = user_id(session).await?;
    let token = session.map(|s| s.access_token.as_str());
    let (status, rows) = sb(reqwest::Method::GET, &format!("/rest/v1/profiles?select=*&id=eq.{uid}"), token, None, None).await?;
    if status >= 400 {
        return Err(err("Could not load your profile."));
    }
    if let Some(row) = rows.as_array().and_then(|a| a.first()) {
        let mut profile = unpack_row(row).data;
        attach_public(&mut profile).await;
        return Ok(json!({"profile": profile}));
    }
    if owner {
        let mut data = default_maple();
        data.insert("slug".into(), json!("maple"));
        data.insert("id".into(), json!(uid));
        return Ok(json!({"profile": data}));
    }
    Ok(json!({"profile": null}))
}

async fn me_put(session: Option<&Session>, body: Value) -> Result<Value, ApiError> {
    let (uid, _email, owner) = user_id(session).await?;
    let token = session.map(|s| s.access_token.as_str());
    let (_, rows) = sb(reqwest::Method::GET, &format!("/rest/v1/profiles?select=*&id=eq.{uid}"), token, None, None).await?;
    let existing = rows.as_array().and_then(|a| a.first()).cloned();
    let (slug, mut current, existed) = if let Some(row) = existing {
        let slug = row.get("slug").and_then(Value::as_str).unwrap_or("").to_string();
        (slug, unpack_row(&row).data, true)
    } else {
        let slug = if owner { "maple".to_string() } else { norm_slug(body.get("slug").and_then(Value::as_str).unwrap_or("")) };
        if let Some(problem) = slug_problem(&slug, owner) {
            return Err(err(problem));
        }
        let mut data = if slug == "maple" { default_maple() } else { default_new() };
        data.insert("slug".into(), json!(slug.clone()));
        (slug, data, false)
    };
    if let Some(obj) = body.as_object() {
        for (key, value) in obj {
            if key != "id" && key != "slug" && key != "visits" && key != "likes" && key != "reactions" && key != "badges" {
                current.insert(key.clone(), value.clone());
            }
        }
    }
    clean_profile(&mut current);
    let packed = pack_profile(&slug, &current);
    let (status, saved) = if existed {
        sb(reqwest::Method::PATCH, &format!("/rest/v1/profiles?id=eq.{uid}"), token, Some(json!({"name": packed})), Some("return=representation")).await?
    } else {
        sb(reqwest::Method::POST, "/rest/v1/profiles", token, Some(json!({"id": uid, "slug": slug, "name": packed})), Some("return=representation")).await?
    };
    if status >= 400 {
        return Err(fail(status, &saved, "Could not save. Please try again."));
    }
    let row = saved.as_array().and_then(|a| a.first()).ok_or_else(|| err("Not allowed to edit this profile."))?;
    let mut profile = unpack_row(row).data;
    attach_public(&mut profile).await;
    Ok(json!({"profile": profile}))
}

async fn profile_get(slug: &str) -> Result<Value, ApiError> {
    let slug = norm_slug(slug);
    let (status, rows) = sb(reqwest::Method::GET, &format!("/rest/v1/profiles?select=*&slug=eq.{}", enc(&slug)), None, None, None).await?;
    if status >= 400 {
        return Err(err("Could not load this profile."));
    }
    let mut profile = if let Some(row) = rows.as_array().and_then(|a| a.first()) {
        unpack_row(row).data
    } else if slug == "maple" {
        let mut data = default_maple();
        data.insert("slug".into(), json!("maple"));
        data
    } else {
        return Err(err("Not found"));
    };
    let _ = rpc("bump_visit", json!({"p_slug": slug})).await;
    attach_public(&mut profile).await;
    Ok(Value::Object(profile))
}

async fn attach_public(profile: &mut Map<String, Value>) {
    let slug = profile.get("slug").and_then(Value::as_str).unwrap_or("").to_string();
    if let Ok((_, rows)) = sb(reqwest::Method::GET, &format!("/rest/v1/profile_stats?select=*&slug=eq.{}", enc(&slug)), None, None, None).await {
        if let Some(stats) = rows.as_array().and_then(|a| a.first()) {
            profile.insert("visits".into(), stats.get("visits").cloned().unwrap_or(json!(0)));
            profile.insert("likes".into(), stats.get("likes").cloned().unwrap_or(json!(0)));
            profile.insert("reactions".into(), stats.get("reactions").cloned().unwrap_or(json!({})));
        }
    }
    if let Ok((_, rows)) = sb(reqwest::Method::GET, &format!("/rest/v1/profile_badges?select=verified,crown,music_artist,seller&slug=eq.{}", enc(&slug)), None, None, None).await {
        let row = rows.as_array().and_then(|a| a.first()).cloned().unwrap_or(json!({}));
        profile.insert("badges".into(), json!({
            "verified": row.get("verified").and_then(Value::as_bool).unwrap_or(false),
            "crown": row.get("crown").and_then(Value::as_bool).unwrap_or(false),
            "musicArtist": row.get("music_artist").and_then(Value::as_bool).unwrap_or(false),
            "seller": row.get("seller").and_then(Value::as_bool).unwrap_or(false),
        }));
    }
}

async fn rpc(name: &str, args: Value) -> Result<Value, ApiError> {
    let (status, data) = sb(reqwest::Method::POST, &format!("/rest/v1/rpc/{name}"), None, Some(args), None).await?;
    if status >= 400 {
        return Err(err("Could not save that. Please try again."));
    }
    let row = data.as_array().and_then(|a| a.first()).cloned().unwrap_or(data);
    Ok(row)
}

async fn slug_check(slug: &str, session: Option<&Session>) -> Result<Value, ApiError> {
    let slug = norm_slug(slug);
    let owner = session.map(|s| is_owner_email(&s.email)).unwrap_or(false);
    if let Some(problem) = slug_problem(&slug, owner) {
        return Ok(json!({"available": false, "reason": problem}));
    }
    let (_, rows) = sb(reqwest::Method::GET, &format!("/rest/v1/profiles?select=id&slug=eq.{}", enc(&slug)), None, None, None).await?;
    let taken = rows.as_array().map(|a| !a.is_empty()).unwrap_or(false);
    if taken {
        Ok(json!({"available": false, "reason": "Already claimed. Choose another."}))
    } else {
        Ok(json!({"available": true, "reason": null}))
    }
}

async fn directory_stats(query: &[(String, String)]) -> Result<Value, ApiError> {
    let sort = if q(query, "sort") == "likes" { "likes" } else { "visits" };
    let limit = q(query, "limit").parse::<i64>().unwrap_or(24).clamp(1, 30);
    let search = q(query, "q").trim().to_string();
    let mut filter = String::new();
    if !search.is_empty() {
        let (_, found) = sb(reqwest::Method::GET, &format!("/rest/v1/profiles?select=slug&or=(slug.ilike.*{0}*,name.ilike.*{0}*)&limit=60", enc(&search)), None, None, None).await?;
        let slugs: Vec<String> = found.as_array().cloned().unwrap_or_default().into_iter().filter_map(|row| row.get("slug").and_then(Value::as_str).map(|s| s.to_string())).collect();
        if slugs.is_empty() {
            return Ok(json!({"rows": [], "total": 0}));
        }
        filter = format!("&slug=in.({})", slugs.join(","));
    }
    let path = format!("/rest/v1/profile_stats?select=slug,visits,likes&order={sort}.desc.nullslast,slug.asc&limit={limit}{filter}");
    let (status, rows) = sb(reqwest::Method::GET, &path, None, None, None).await?;
    if status >= 400 {
        return Err(err("Could not load the list."));
    }
    let total = rows.as_array().map(|a| a.len()).unwrap_or(0);
    Ok(json!({"rows": rows, "total": total}))
}

async fn directory_cards(query: &[(String, String)]) -> Result<Value, ApiError> {
    let slugs: Vec<String> = q(query, "slugs").split(',').map(norm_slug).filter(|s| !s.is_empty()).take(24).collect();
    if slugs.is_empty() {
        return Ok(json!({"cards": {}}));
    }
    let (_, rows) = sb(reqwest::Method::GET, &format!("/rest/v1/profiles?select=id,slug,name&slug=in.({})", slugs.join(",")), None, None, None).await?;
    let mut cards = Map::new();
    for row in rows.as_array().cloned().unwrap_or_default() {
        let profile = unpack_row(&row);
        if profile.data.get("listed").and_then(Value::as_bool) == Some(false) {
            continue;
        }
        let slug = profile.slug();
        cards.insert(slug.clone(), json!({
            "slug": slug,
            "name": profile.name(),
            "role": profile.str("role"),
            "city": profile.str("city"),
            "country": profile.str("country"),
            "avatar": profile.str("avatar"),
        }));
    }
    Ok(json!({"cards": cards}))
}

async fn forum_posts(token: Option<&str>, _query: &[(String, String)]) -> Result<Value, ApiError> {
    let token = token.ok_or_else(|| err("Please log in to use the forum."))?;
    let path = "/rest/v1/forum_posts?select=id,author,author_slug,author_name,category,title,body,image,created_at,pinned,forum_likes(count),forum_comments(count)&order=created_at.desc&limit=30";
    let (status, rows) = sb(reqwest::Method::GET, path, Some(token), None, None).await?;
    if status >= 400 {
        return Err(err("Could not load the forum."));
    }
    let posts: Vec<Value> = rows.as_array().cloned().unwrap_or_default().into_iter().map(|row| {
        json!({
            "id": row.get("id"),
            "slug": row.get("author_slug"),
            "name": row.get("author_name"),
            "cat": row.get("category"),
            "title": row.get("title"),
            "body": row.get("body"),
            "image": row.get("image"),
            "pinned": row.get("pinned"),
            "likes": row.pointer("/forum_likes/0/count").cloned().unwrap_or(json!(0)),
            "comments": row.pointer("/forum_comments/0/count").cloned().unwrap_or(json!(0)),
            "liked": false,
        })
    }).collect();
    Ok(json!({"posts": posts, "pinned": []}))
}

async fn forum_create(session: Option<&Session>, body: Value) -> Result<Value, ApiError> {
    let (uid, _, _) = user_id(session).await?;
    let token = session.map(|s| s.access_token.as_str());
    let title = body.get("title").and_then(Value::as_str).unwrap_or("").trim();
    if title.is_empty() {
        return Err(err("Give your post a title."));
    }
    let me = me_get(session).await?;
    let profile = me.get("profile").cloned().unwrap_or(json!({}));
    let (status, data) = sb(reqwest::Method::POST, "/rest/v1/forum_posts", token, Some(json!({
        "author": uid,
        "author_slug": profile.get("slug").and_then(Value::as_str).unwrap_or(""),
        "author_name": profile.get("name").and_then(Value::as_str).unwrap_or("Member"),
        "category": body.get("category").and_then(Value::as_str).unwrap_or("general"),
        "title": title,
        "body": body.get("body").and_then(Value::as_str).unwrap_or(""),
    })), Some("return=minimal")).await?;
    if status >= 400 {
        return Err(fail(status, &data, "Could not post. Please try again."));
    }
    Ok(json!({"ok": true}))
}

async fn forum_comments(token: Option<&str>, id: &str) -> Result<Value, ApiError> {
    let token = token.ok_or_else(|| err("Please log in."))?;
    let (_, rows) = sb(reqwest::Method::GET, &format!("/rest/v1/forum_comments?select=id,author_slug,author_name,body,created_at&post=eq.{id}&order=created_at.asc&limit=100"), Some(token), None, None).await?;
    let comments: Vec<Value> = rows.as_array().cloned().unwrap_or_default().into_iter().map(|row| json!({
        "id": row.get("id"), "slug": row.get("author_slug"), "name": row.get("author_name"), "body": row.get("body")
    })).collect();
    Ok(json!({"comments": comments}))
}

async fn forum_comment(session: Option<&Session>, id: &str, body: Value) -> Result<Value, ApiError> {
    let (uid, _, _) = user_id(session).await?;
    let token = session.map(|s| s.access_token.as_str());
    let text = body.get("body").and_then(Value::as_str).unwrap_or("").trim();
    if text.is_empty() {
        return Err(err("Write a comment first."));
    }
    let me = me_get(session).await?;
    let profile = me.get("profile").cloned().unwrap_or(json!({}));
    let (status, data) = sb(reqwest::Method::POST, "/rest/v1/forum_comments", token, Some(json!({
        "post": id, "author": uid,
        "author_slug": profile.get("slug"), "author_name": profile.get("name"),
        "body": text
    })), Some("return=minimal")).await?;
    if status >= 400 {
        return Err(fail(status, &data, "Could not comment."));
    }
    Ok(json!({"ok": true}))
}

async fn forum_like(session: Option<&Session>, id: &str, on: bool) -> Result<Value, ApiError> {
    let (uid, _, _) = user_id(session).await?;
    let token = session.map(|s| s.access_token.as_str());
    if on {
        let _ = sb(reqwest::Method::POST, "/rest/v1/forum_likes", token, Some(json!({"post": id, "user_id": uid})), Some("return=minimal")).await?;
    } else {
        let _ = sb(reqwest::Method::DELETE, &format!("/rest/v1/forum_likes?post=eq.{id}&user_id=eq.{uid}"), token, None, None).await?;
    }
    Ok(json!({"ok": true}))
}

async fn dms(session: Option<&Session>) -> Result<Value, ApiError> {
    let (uid, _, _) = user_id(session).await?;
    let token = session.map(|s| s.access_token.as_str());
    let (_, rows) = sb(reqwest::Method::GET, &format!("/rest/v1/forum_dms?select=sender,sender_slug,sender_name,recipient,recipient_slug,recipient_name,body,read,created_at&or=(sender.eq.{uid},recipient.eq.{uid})&order=created_at.desc&limit=200"), token, None, None).await?;
    let mut threads = Map::new();
    for row in rows.as_array().cloned().unwrap_or_default() {
        let mine = row.get("sender").and_then(Value::as_str) == Some(uid.as_str());
        let key = if mine { row.get("recipient_slug") } else { row.get("sender_slug") }.and_then(Value::as_str).unwrap_or("").to_string();
        threads.entry(key).or_insert(json!({
            "slug": if mine { row.get("recipient_slug") } else { row.get("sender_slug") },
            "name": if mine { row.get("recipient_name") } else { row.get("sender_name") },
            "last": row.get("body"),
        }));
    }
    Ok(json!({"threads": threads.into_iter().map(|(_, v)| v).collect::<Vec<_>>()}))
}

async fn dm_thread(session: Option<&Session>, slug: &str) -> Result<Value, ApiError> {
    let (uid, _, _) = user_id(session).await?;
    let token = session.map(|s| s.access_token.as_str());
    let (_, people) = sb(reqwest::Method::GET, &format!("/rest/v1/profiles?select=id,slug,name&slug=eq.{}", enc(&norm_slug(slug))), None, None, None).await?;
    let other = people.as_array().and_then(|a| a.first()).ok_or_else(|| err("No member has that link."))?;
    let other_id = other.get("id").and_then(Value::as_str).unwrap_or("");
    let path = format!("/rest/v1/forum_dms?select=id,sender,body,created_at&or=(and(sender.eq.{uid},recipient.eq.{other_id}),and(sender.eq.{other_id},recipient.eq.{uid}))&order=created_at.asc&limit=200");
    let (_, rows) = sb(reqwest::Method::GET, &path, token, None, None).await?;
    let mut friends = false;
    let mut heard_me = false;
    let mut heard_them = false;
    let messages: Vec<Value> = rows.as_array().cloned().unwrap_or_default().into_iter().map(|row| {
        let mine = row.get("sender").and_then(Value::as_str) == Some(uid.as_str());
        if mine { heard_me = true; } else { heard_them = true; }
        json!({
            "id": row.get("id"),
            "mine": mine,
            "body": row.get("body"),
        })
    }).collect();
    friends = heard_me && heard_them;
    let mut ids = [uid.clone(), other_id.to_string()];
    ids.sort();
    Ok(json!({"messages": messages, "friends": friends, "room": format!("dm:{}:{}", ids[0], ids[1]), "name": unpack_row(other).name()}))
}

async fn dm_send(session: Option<&Session>, slug: &str, body: Value) -> Result<Value, ApiError> {
    let (uid, _, _) = user_id(session).await?;
    let token = session.map(|s| s.access_token.as_str());
    let text = body.get("body").and_then(Value::as_str).unwrap_or("").trim();
    if text.is_empty() {
        return Err(err("Write a message first."));
    }
    let me = me_get(session).await?;
    let profile = me.get("profile").cloned().unwrap_or(json!({}));
    let (_, people) = sb(reqwest::Method::GET, &format!("/rest/v1/profiles?select=id,slug,name&slug=eq.{}", enc(&norm_slug(slug))), None, None, None).await?;
    let other = people.as_array().and_then(|a| a.first()).ok_or_else(|| err("No member has that link."))?;
    let (status, data) = sb(reqwest::Method::POST, "/rest/v1/forum_dms", token, Some(json!({
        "sender": uid,
        "sender_slug": profile.get("slug"),
        "sender_name": profile.get("name"),
        "recipient": other.get("id"),
        "recipient_slug": other.get("slug"),
        "recipient_name": unpack_row(other).name(),
        "body": text,
    })), Some("return=minimal")).await?;
    if status >= 400 {
        return Err(fail(status, &data, "Could not send."));
    }
    Ok(json!({"ok": true}))
}

async fn forum_avatars(token: Option<&str>, query: &[(String, String)]) -> Result<Value, ApiError> {
    let _ = token.ok_or_else(|| err("Please log in to use the forum."))?;
    let slugs: Vec<String> = query.iter().find(|(k, _)| k == "slugs").map(|(_, v)| v.as_str()).unwrap_or("").split(',').map(norm_slug).filter(|s| !s.is_empty()).take(40).collect();
    let mut out = serde_json::Map::new();
    if slugs.is_empty() {
        return Ok(json!({"avatars": out}));
    }
    let (_, rows) = sb(reqwest::Method::GET, &format!("/rest/v1/profiles?select=id,slug,name&slug=in.({})", slugs.join(",")), token, None, None).await?;
    for row in rows.as_array().cloned().unwrap_or_default() {
        let profile = unpack_row(&row);
        let avatar = profile.str("avatar");
        if !avatar.is_empty() {
            out.insert(profile.slug(), json!(avatar));
        }
    }
    Ok(json!({"avatars": out}))
}

async fn groups(session: Option<&Session>) -> Result<Value, ApiError> {
    let (uid, _, _) = user_id(session).await?;
    let token = session.map(|s| s.access_token.as_str());
    let (_, memberships) = sb(reqwest::Method::GET, &format!("/rest/v1/mid_group_members?select=group_id,mid_groups(id,name)&user_id=eq.{uid}"), token, None, None).await?;
    let groups: Vec<Value> = memberships.as_array().cloned().unwrap_or_default().into_iter().filter_map(|row| {
        let group = row.get("mid_groups")?;
        Some(json!({"id": group.get("id"), "name": group.get("name")}))
    }).collect();
    Ok(json!({"groups": groups}))
}

async fn group_create(session: Option<&Session>, body: Value) -> Result<Value, ApiError> {
    let (uid, _, _) = user_id(session).await?;
    let token = session.map(|s| s.access_token.as_str());
    let name = body.get("name").and_then(Value::as_str).unwrap_or("").trim();
    if name.is_empty() {
        return Err(err("Give the group a name."));
    }
    let me = me_get(session).await?;
    let profile = me.get("profile").cloned().unwrap_or(json!({}));
    let (status, created) = sb(reqwest::Method::POST, "/rest/v1/mid_groups", token, Some(json!({"name": name, "owner": uid})), Some("return=representation")).await?;
    if status >= 400 {
        return Err(fail(status, &created, "Could not create the group."));
    }
    let group_id = created.as_array().and_then(|a| a.first()).and_then(|g| g.get("id")).and_then(Value::as_str).unwrap_or("").to_string();
    if group_id.is_empty() {
        return Err(err("Could not create the group."));
    }
    let _ = sb(reqwest::Method::POST, "/rest/v1/mid_group_members", token, Some(json!({
        "group_id": group_id, "user_id": uid, "slug": profile.get("slug"), "name": profile.get("name")
    })), Some("return=minimal")).await?;
    for slug in body.get("members").and_then(Value::as_array).cloned().unwrap_or_default() {
        let slug = norm_slug(slug.as_str().unwrap_or(""));
        if slug.is_empty() { continue; }
        let (_, people) = sb(reqwest::Method::GET, &format!("/rest/v1/profiles?select=id,slug,name&slug=eq.{}", enc(&slug)), token, None, None).await?;
        if let Some(person) = people.as_array().and_then(|a| a.first()) {
            let _ = sb(reqwest::Method::POST, "/rest/v1/mid_group_members", token, Some(json!({
                "group_id": group_id,
                "user_id": person.get("id"),
                "slug": person.get("slug"),
                "name": unpack_row(person).name()
            })), Some("return=minimal")).await?;
        }
    }
    Ok(json!({"id": group_id, "name": name}))
}

async fn group_messages(session: Option<&Session>, id: &str) -> Result<Value, ApiError> {
    let (uid, _, _) = user_id(session).await?;
    let token = session.map(|s| s.access_token.as_str());
    let (_, rows) = sb(reqwest::Method::GET, &format!("/rest/v1/mid_group_messages?select=id,sender,sender_slug,sender_name,body,created_at&group_id=eq.{}&order=created_at.asc&limit=200", enc(id)), token, None, None).await?;
    let messages: Vec<Value> = rows.as_array().cloned().unwrap_or_default().into_iter().map(|row| json!({
        "id": row.get("id"),
        "mine": row.get("sender").and_then(Value::as_str) == Some(uid.as_str()),
        "name": row.get("sender_name"),
        "body": row.get("body"),
    })).collect();
    Ok(json!({"messages": messages}))
}

async fn group_send(session: Option<&Session>, id: &str, body: Value) -> Result<Value, ApiError> {
    let (uid, _, _) = user_id(session).await?;
    let token = session.map(|s| s.access_token.as_str());
    let text = body.get("body").and_then(Value::as_str).unwrap_or("").trim();
    if text.is_empty() {
        return Err(err("Write a message first."));
    }
    let me = me_get(session).await?;
    let profile = me.get("profile").cloned().unwrap_or(json!({}));
    let (status, data) = sb(reqwest::Method::POST, "/rest/v1/mid_group_messages", token, Some(json!({
        "group_id": id,
        "sender": uid,
        "sender_slug": profile.get("slug"),
        "sender_name": profile.get("name"),
        "body": text,
    })), Some("return=minimal")).await?;
    if status >= 400 {
        return Err(fail(status, &data, "Could not send."));
    }
    Ok(json!({"ok": true}))
}

async fn notifications(session: Option<&Session>) -> Result<Value, ApiError> {
    let (uid, _, _) = user_id(session).await?;
    let token = session.map(|s| s.access_token.as_str());
    let (_, rows) = sb(reqwest::Method::GET, &format!("/rest/v1/forum_notifications?select=kind,post_title,actor_name,snippet,read,created_at&user_id=eq.{uid}&order=created_at.desc&limit=40"), token, None, None).await?;
    Ok(json!({"items": rows}))
}

async fn mark_read(session: Option<&Session>) -> Result<Value, ApiError> {
    let (uid, _, _) = user_id(session).await?;
    let token = session.map(|s| s.access_token.as_str());
    let _ = sb(reqwest::Method::PATCH, &format!("/rest/v1/forum_notifications?user_id=eq.{uid}&read=eq.false"), token, Some(json!({"read": true})), Some("return=minimal")).await?;
    Ok(json!({"ok": true}))
}

async fn anon_list(session: Option<&Session>) -> Result<Value, ApiError> {
    let token = session.map(|s| s.access_token.as_str()).ok_or_else(|| err("Log in first."))?;
    let (_, rows) = sb(reqwest::Method::GET, "/rest/v1/anon_messages?select=id,body,drawing,created_at&order=created_at.desc&limit=100", Some(token), None, None).await?;
    Ok(json!({"messages": rows}))
}

async fn anon_send(slug: &str, body: Value) -> Result<Value, ApiError> {
    let (_, rows) = sb(reqwest::Method::GET, &format!("/rest/v1/profiles?select=id&slug=eq.{}", enc(&norm_slug(slug))), None, None, None).await?;
    let owner = rows.as_array().and_then(|a| a.first()).and_then(|r| r.get("id")).and_then(Value::as_str).ok_or_else(|| err("Card not found."))?;
    let text = body.get("text").and_then(Value::as_str).unwrap_or("");
    let (status, data) = sb(reqwest::Method::POST, "/rest/v1/anon_messages", None, Some(json!({"owner": owner, "body": text, "drawing": ""})), Some("return=minimal")).await?;
    if status >= 400 {
        return Err(fail(status, &data, "Could not send right now."));
    }
    Ok(json!({"ok": true}))
}

async fn market(query: &[(String, String)]) -> Result<Value, ApiError> {
    let id = q(query, "id");
    let filter = if id.is_empty() { String::new() } else { format!("&id=eq.{id}") };
    let path = format!("/rest/v1/products?active=eq.true{filter}&select=id,title,description,price_ringgit,sellers(slug,display_name,approved)&order=created_at.desc");
    let (status, rows) = sb(reqwest::Method::GET, &path, None, None, None).await?;
    if status >= 400 {
        return Ok(json!({"products": []}));
    }
    let products: Vec<Value> = rows.as_array().cloned().unwrap_or_default().into_iter().filter(|p| p.pointer("/sellers/approved").and_then(Value::as_bool) != Some(false)).map(|p| json!({
        "id": p.get("id"),
        "title": p.get("title"),
        "description": p.get("description"),
        "price": p.get("price_ringgit"),
        "sellerName": p.pointer("/sellers/display_name"),
    })).collect();
    Ok(json!({"products": products}))
}

async fn link_meta(url: &str, spotify: bool) -> Result<Value, ApiError> {
    let url = url.trim();
    if url.is_empty() {
        return Err(err("Paste a link first."));
    }
    let endpoint = if spotify {
        format!("https://open.spotify.com/oembed?url={}", enc(url))
    } else {
        format!("https://www.youtube.com/oembed?url={}&format=json", enc(url))
    };
    let client = reqwest::Client::new();
    let data = client.get(endpoint).send().await.map_err(|_| err("Could not read that link."))?.json::<Value>().await.unwrap_or(json!({}));
    Ok(json!({
        "url": url,
        "title": data.get("title").and_then(Value::as_str).unwrap_or(url),
        "artist": data.get("author_name").and_then(Value::as_str).unwrap_or(""),
        "art": data.get("thumbnail_url").and_then(Value::as_str).unwrap_or(""),
    }))
}

async fn album_tracks(url: &str) -> Result<Value, ApiError> {
    let raw = url.trim();
    if raw.is_empty() {
        return Err(err("Paste an album or playlist link first."));
    }
    let spotify = mid_core::links::clean_spotify(raw);
    let playlist = mid_core::links::clean_youtube_playlist(raw);
    let client = reqwest::Client::new();
    if spotify.contains("/album/") || spotify.contains("/playlist/") || !playlist.is_empty() {
        let meta_url = if playlist.is_empty() { spotify.clone() } else { playlist.clone() };
        let endpoint = if playlist.is_empty() {
            format!("https://open.spotify.com/oembed?url={}", enc(&meta_url))
        } else {
            format!("https://www.youtube.com/oembed?url={}&format=json", enc(&meta_url))
        };
        let data = match client.get(endpoint).send().await {
            Ok(response) if response.status().is_success() => response.json::<Value>().await.unwrap_or(json!({})),
            _ => json!({}),
        };
        let title = data.get("title").and_then(Value::as_str).unwrap_or(if playlist.is_empty() { "Album" } else { "Playlist" });
        let art = data.get("thumbnail_url").and_then(Value::as_str).unwrap_or("");
        let artist = data.get("author_name").and_then(Value::as_str).unwrap_or("");
        return Ok(json!({
            "kind": if playlist.is_empty() { "album" } else { "youtube-playlist" },
            "title": title,
            "tracks": [{
                "url": meta_url,
                "title": title,
                "artist": artist,
                "art": art
            }]
        }));
    }
    Err(err("Use a Spotify album or playlist link, or a YouTube playlist link."))
}

async fn anilist(query: &str) -> Result<Value, ApiError> {
    let client = reqwest::Client::new();
    let body = json!({
        "query": "query($q:String){Page(perPage:8){media(search:$q,type:ANIME){id title{romaji english} coverImage{large} seasonYear episodes format genres averageScore}}}",
        "variables": { "q": query }
    });
    let data = client.post("https://graphql.anilist.co").json(&body).send().await.map_err(|_| err("Could not search anime."))?.json::<Value>().await.unwrap_or(json!({}));
    let results = data.pointer("/data/Page/media").cloned().unwrap_or(json!([]));
    Ok(json!({"results": results}))
}
