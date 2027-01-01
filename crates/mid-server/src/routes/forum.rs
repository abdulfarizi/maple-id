use super::{auth::user_from, parse_json};
use crate::{err, json_status, AppState};
use axum::{
    body::Bytes,
    http::{HeaderMap, Method, StatusCode},
    response::Response,
};
use mid_core::{norm_slug, unpack_row};
use serde_json::{json, Value};
use std::collections::HashMap;

const CATS: &[&str] = &["general", "gaming", "showcase", "help"];

pub async fn handle(state: &AppState, method: &Method, rest: &[&str], headers: &HeaderMap, query: &HashMap<String, String>, body: &Bytes) -> Response {
    let (token, uid, _email, owner) = match user_from(state, headers).await {
        Ok(v) => v,
        Err(_) => return err(StatusCode::UNAUTHORIZED, "Please log in to use the forum."),
    };
    match (method, rest) {
        (&Method::GET, ["avatars"]) => avatars(state, &token, query).await,
        (&Method::GET, ["posts"]) => list_posts(state, &token, &uid, owner, query).await,
        (&Method::POST, ["posts"]) => create_post(state, &token, &uid, body).await,
        (&Method::DELETE, ["posts", id]) => delete_row(state, &token, "forum_posts", id).await,
        (&Method::GET, ["posts", id, "comments"]) => list_comments(state, &token, &uid, owner, id).await,
        (&Method::POST, ["posts", id, "comments"]) => add_comment(state, &token, &uid, id, body).await,
        (&Method::DELETE, ["comments", id]) => delete_row(state, &token, "forum_comments", id).await,
        (&Method::POST, ["posts", id, "like"]) => like(state, &token, &uid, id, true).await,
        (&Method::DELETE, ["posts", id, "like"]) => like(state, &token, &uid, id, false).await,
        (&Method::POST, ["posts", id, "pin"]) => pin(state, &token, owner, id, body).await,
        (&Method::POST, ["posts", id, "report"]) => report(state, &token, &uid, "post", id, body).await,
        (&Method::POST, ["comments", id, "report"]) => report(state, &token, &uid, "comment", id, body).await,
        (&Method::GET, ["reports"]) => reports(state, &token, owner).await,
        (&Method::DELETE, ["reports", kind, id]) => clear_report(state, &token, owner, kind, id).await,
        (&Method::GET, ["notifications"]) => notifications(state, &token, &uid, owner).await,
        (&Method::POST, ["notifications", "read"]) => mark_read(state, &token, &uid).await,
        (&Method::GET, ["dms"]) => dm_threads(state, &token, &uid).await,
        (&Method::GET, ["dms", slug]) => dm_thread(state, &token, &uid, slug).await,
        (&Method::POST, ["dms", slug]) => dm_send(state, &token, &uid, slug, body).await,
        _ => err(StatusCode::NOT_FOUND, "Not supported"),
    }
}

async fn who(state: &AppState, token: &str, uid: &str) -> (String, String) {
    if let Ok(r) = state.sb.get(&format!("/rest/v1/profiles?select=*&id=eq.{uid}"), Some(token)).await {
        if r.status().is_success() {
            if let Some(row) = state.sb.json_or_empty(r).await.as_array().and_then(|a| a.first()) {
                let p = unpack_row(row);
                return (p.name().chars().take(80).collect(), p.slug().chars().take(40).collect());
            }
        }
    }
    ("Member".into(), String::new())
}

async fn avatars(state: &AppState, token: &str, query: &HashMap<String, String>) -> Response {
    let slugs: Vec<String> = query.get("slugs").cloned().unwrap_or_default().split(',').map(|s| s.trim().to_lowercase()).filter(|s| !s.is_empty()).take(12).collect();
    if slugs.is_empty() {
        return json_status(StatusCode::OK, json!({"avatars": {}}));
    }
    let mut out = serde_json::Map::new();
    if let Ok(r) = state.sb.get(&format!("/rest/v1/profiles?select=id,slug,name&slug=in.({})", slugs.join(",")), Some(token)).await {
        if r.status().is_success() {
            for row in state.sb.json_or_empty(r).await.as_array().cloned().unwrap_or_default() {
                let p = unpack_row(&row);
                let a = p.str("avatar");
                if a.starts_with("https://") || a.starts_with("data:image/") {
                    out.insert(p.slug(), json!(a));
                }
            }
        }
    }
    json_status(StatusCode::OK, json!({"avatars": out}))
}

async fn list_posts(state: &AppState, token: &str, uid: &str, owner: bool, query: &HashMap<String, String>) -> Response {
    let base = "id,author,author_slug,author_name,category,title,body,image,created_at,forum_likes(count),forum_comments(count)";
    let mut filt = String::new();
    if let Some(cat) = query.get("cat") {
        if CATS.contains(&cat.as_str()) {
            filt.push_str(&format!("&category=eq.{cat}"));
        }
    }
    if let Some(q) = query.get("q") {
        let q: String = q.chars().filter(|c| c.is_alphanumeric() || c.is_whitespace() || *c == '-').take(40).collect();
        if !q.trim().is_empty() {
            filt.push_str(&format!("&or=(title.ilike.*{0}*,body.ilike.*{0}*)", enc(q.trim())));
        }
    }
    let mut cur = String::new();
    if let Some(before) = query.get("before") {
        cur = format!("&created_at=lt.{}", enc(before));
    }
    let path = format!("/rest/v1/forum_posts?select={base},pinned&pinned=eq.false&order=created_at.desc&limit=21{filt}{cur}");
    let r = match state.sb.get(&path, Some(token)).await {
        Ok(r) if r.status().is_success() => r,
        _ => {
            let fallback = format!("/rest/v1/forum_posts?select={base}&order=created_at.desc&limit=21{filt}{cur}");
            match state.sb.get(&fallback, Some(token)).await {
                Ok(r) if r.status().is_success() => r,
                _ => return err(StatusCode::SERVICE_UNAVAILABLE, "Could not load the forum. Has the forum SQL been run in Supabase?"),
            }
        }
    };
    let mut rows = state.sb.json_or_empty(r).await.as_array().cloned().unwrap_or_default();
    let more = rows.len() > 20;
    rows.truncate(20);
    let mut pinned = Vec::new();
    if query.get("before").is_none() {
        let pin_path = format!("/rest/v1/forum_posts?select={base},pinned&pinned=eq.true&order=created_at.desc&limit=5{filt}");
        if let Ok(pr) = state.sb.get(&pin_path, Some(token)).await {
            if pr.status().is_success() {
                pinned = state.sb.json_or_empty(pr).await.as_array().cloned().unwrap_or_default();
            }
        }
    }
    let ids: Vec<String> = rows.iter().chain(pinned.iter()).filter_map(|x| x.get("id").and_then(Value::as_str).map(|s| s.to_string())).collect();
    let mut mine = Vec::new();
    if !ids.is_empty() {
        if let Ok(lr) = state.sb.get(&format!("/rest/v1/forum_likes?select=post&user_id=eq.{uid}&post=in.({})", ids.join(",")), Some(token)).await {
            if lr.status().is_success() {
                mine = state.sb.json_or_empty(lr).await.as_array().cloned().unwrap_or_default().into_iter().filter_map(|x| x.get("post").and_then(Value::as_str).map(|s| s.to_string())).collect();
            }
        }
    }
    let map = |x: &Value| {
        let id = x.get("id").and_then(Value::as_str).unwrap_or("");
        json!({
            "id": id,
            "mine": x.get("author").and_then(Value::as_str) == Some(uid),
            "slug": x.get("author_slug"),
            "name": x.get("author_name"),
            "cat": x.get("category"),
            "title": x.get("title"),
            "body": x.get("body"),
            "image": x.get("image"),
            "at": x.get("created_at"),
            "pinned": x.get("pinned").and_then(Value::as_bool).unwrap_or(false),
            "likes": count_of(x, "forum_likes"),
            "comments": count_of(x, "forum_comments"),
            "liked": mine.iter().any(|p| p == id),
        })
    };
    json_status(StatusCode::OK, json!({
        "more": more,
        "me": {"mod": owner},
        "pinned": pinned.iter().map(map).collect::<Vec<_>>(),
        "posts": rows.iter().map(map).collect::<Vec<_>>(),
    }))
}

fn count_of(x: &Value, key: &str) -> i64 {
    x.get(key).and_then(|v| v.as_array()).and_then(|a| a.first()).and_then(|o| o.get("count")).and_then(Value::as_i64).unwrap_or(0)
}

async fn create_post(state: &AppState, token: &str, uid: &str, body: &Bytes) -> Response {
    let b = parse_json(body);
    let title = b.get("title").and_then(Value::as_str).unwrap_or("").trim().chars().take(120).collect::<String>();
    let text = b.get("body").and_then(Value::as_str).unwrap_or("").trim().chars().take(2000).collect::<String>();
    let cat = b.get("category").and_then(Value::as_str).unwrap_or("general");
    let cat = if CATS.contains(&cat) { cat } else { "general" };
    let mut image = b.get("image").and_then(Value::as_str).unwrap_or("").trim().to_string();
    if !image.is_empty() && !(image.len() <= 500 && image.starts_with("https://")) {
        image.clear();
    }
    if title.is_empty() {
        return err(StatusCode::BAD_REQUEST, "Give your post a title.");
    }
    let (name, slug) = who(state, token, uid).await;
    match state.sb.call(reqwest::Method::POST, "/rest/v1/forum_posts", Some(token), Some(json!({
        "author": uid, "author_slug": slug, "author_name": name, "category": cat, "title": title, "body": text, "image": image
    })), &[("Prefer", "return=minimal")], false).await {
        Ok(r) if r.status().is_success() => json_status(StatusCode::OK, json!({"ok": true})),
        _ => err(StatusCode::TOO_MANY_REQUESTS, "Could not post. Please try again."),
    }
}

async fn delete_row(state: &AppState, token: &str, table: &str, id: &str) -> Response {
    if !uuid_ok(id) {
        return err(StatusCode::BAD_REQUEST, "Unknown item.");
    }
    match state.sb.call(reqwest::Method::DELETE, &format!("/rest/v1/{table}?id=eq.{id}"), Some(token), None, &[], false).await {
        Ok(r) if r.status().is_success() => json_status(StatusCode::OK, json!({"ok": true})),
        _ => err(StatusCode::SERVICE_UNAVAILABLE, "Could not delete."),
    }
}

async fn list_comments(state: &AppState, token: &str, uid: &str, owner: bool, id: &str) -> Response {
    if !uuid_ok(id) {
        return err(StatusCode::BAD_REQUEST, "Unknown post.");
    }
    match state.sb.get(&format!("/rest/v1/forum_comments?select=id,author,author_slug,author_name,body,created_at&post=eq.{id}&order=created_at.asc&limit=100"), Some(token)).await {
        Ok(r) if r.status().is_success() => {
            let rows = state.sb.json_or_empty(r).await.as_array().cloned().unwrap_or_default();
            let comments: Vec<Value> = rows.iter().map(|x| json!({
                "id": x.get("id"), "mine": x.get("author").and_then(Value::as_str) == Some(uid),
                "slug": x.get("author_slug"), "name": x.get("author_name"), "body": x.get("body"), "at": x.get("created_at")
            })).collect();
            json_status(StatusCode::OK, json!({"comments": comments, "mod": owner}))
        }
        _ => err(StatusCode::SERVICE_UNAVAILABLE, "Could not load comments."),
    }
}

async fn add_comment(state: &AppState, token: &str, uid: &str, id: &str, body: &Bytes) -> Response {
    let text = parse_json(body).get("body").and_then(Value::as_str).unwrap_or("").trim().chars().take(500).collect::<String>();
    if text.is_empty() {
        return err(StatusCode::BAD_REQUEST, "Write a comment first.");
    }
    let (name, slug) = who(state, token, uid).await;
    match state.sb.call(reqwest::Method::POST, "/rest/v1/forum_comments", Some(token), Some(json!({
        "post": id, "author": uid, "author_slug": slug, "author_name": name, "body": text
    })), &[("Prefer", "return=minimal")], false).await {
        Ok(r) if r.status().is_success() => json_status(StatusCode::OK, json!({"ok": true})),
        _ => err(StatusCode::TOO_MANY_REQUESTS, "Could not comment. Please try again."),
    }
}

async fn like(state: &AppState, token: &str, uid: &str, id: &str, on: bool) -> Response {
    if on {
        let (name, slug) = who(state, token, uid).await;
        let r = state.sb.call(reqwest::Method::POST, "/rest/v1/forum_likes", Some(token), Some(json!({"post": id, "user_id": uid, "user_name": name, "user_slug": slug})), &[("Prefer", "return=minimal")], false).await;
        let ok = matches!(r, Ok(ref res) if res.status().is_success() || res.status().as_u16() == 409);
        json_status(StatusCode::OK, json!({"ok": ok}))
    } else {
        let r = state.sb.call(reqwest::Method::DELETE, &format!("/rest/v1/forum_likes?post=eq.{id}&user_id=eq.{uid}"), Some(token), None, &[], false).await;
        json_status(StatusCode::OK, json!({"ok": matches!(r, Ok(ref res) if res.status().is_success())}))
    }
}

async fn pin(state: &AppState, token: &str, owner: bool, id: &str, body: &Bytes) -> Response {
    if !owner {
        return err(StatusCode::FORBIDDEN, "Only the admin can pin posts.");
    }
    let pinned = parse_json(body).get("pinned").and_then(Value::as_bool).unwrap_or(false);
    match state.sb.call(reqwest::Method::PATCH, &format!("/rest/v1/forum_posts?id=eq.{id}"), Some(token), Some(json!({"pinned": pinned})), &[("Prefer", "return=minimal")], false).await {
        Ok(r) if r.status().is_success() => json_status(StatusCode::OK, json!({"ok": true})),
        _ => err(StatusCode::SERVICE_UNAVAILABLE, "Could not pin."),
    }
}

async fn report(state: &AppState, token: &str, uid: &str, kind: &str, id: &str, body: &Bytes) -> Response {
    let reason = parse_json(body).get("reason").and_then(Value::as_str).unwrap_or("").trim().chars().take(200).collect::<String>();
    let mut post = id.to_string();
    if kind == "comment" {
        if let Ok(r) = state.sb.get(&format!("/rest/v1/forum_comments?select=post&id=eq.{id}"), Some(token)).await {
            post = state.sb.json_or_empty(r).await.as_array().and_then(|a| a.first()).and_then(|x| x.get("post")).and_then(Value::as_str).unwrap_or("").to_string();
            if post.is_empty() {
                return err(StatusCode::NOT_FOUND, "That comment is gone.");
            }
        }
    }
    match state.sb.call(reqwest::Method::POST, "/rest/v1/forum_reports", Some(token), Some(json!({"kind": kind, "target": id, "post": post, "reporter": uid, "reason": reason})), &[("Prefer", "return=minimal")], false).await {
        Ok(r) if r.status().is_success() || r.status().as_u16() == 409 => json_status(StatusCode::OK, json!({"ok": true})),
        _ => err(StatusCode::TOO_MANY_REQUESTS, "Could not send the report."),
    }
}

async fn reports(state: &AppState, token: &str, owner: bool) -> Response {
    if !owner {
        return err(StatusCode::FORBIDDEN, "Admins only.");
    }
    let Ok(r) = state.sb.get("/rest/v1/forum_reports?select=kind,target,post,reason,created_at&order=created_at.desc&limit=200", Some(token)).await else {
        return json_status(StatusCode::OK, json!({"items": []}));
    };
    let rows = state.sb.json_or_empty(r).await.as_array().cloned().unwrap_or_default();
    json_status(StatusCode::OK, json!({"items": rows}))
}

async fn clear_report(state: &AppState, token: &str, owner: bool, kind: &str, id: &str) -> Response {
    if !owner {
        return err(StatusCode::FORBIDDEN, "Admins only.");
    }
    let _ = state.sb.call(reqwest::Method::DELETE, &format!("/rest/v1/forum_reports?kind=eq.{kind}&target=eq.{id}"), Some(token), None, &[], false).await;
    json_status(StatusCode::OK, json!({"ok": true}))
}

async fn notifications(state: &AppState, token: &str, uid: &str, owner: bool) -> Response {
    let items = match state.sb.get(&format!("/rest/v1/forum_notifications?select=id,kind,post_title,actor_name,actor_slug,snippet,read,created_at&user_id=eq.{uid}&order=created_at.desc&limit=40"), Some(token)).await {
        Ok(r) if r.status().is_success() => state.sb.json_or_empty(r).await.as_array().cloned().unwrap_or_default(),
        _ => vec![],
    };
    let dm = match state.sb.get(&format!("/rest/v1/forum_dms?select=id&recipient=eq.{uid}&read=eq.false&limit=99"), Some(token)).await {
        Ok(r) if r.status().is_success() => state.sb.json_or_empty(r).await.as_array().map(|a| a.len()).unwrap_or(0),
        _ => 0,
    };
    let unread = items.iter().filter(|x| x.get("read").and_then(Value::as_bool) != Some(true)).count();
    json_status(StatusCode::OK, json!({"mod": owner, "dm": dm, "unread": unread, "items": items}))
}

async fn mark_read(state: &AppState, token: &str, uid: &str) -> Response {
    let _ = state.sb.call(reqwest::Method::PATCH, &format!("/rest/v1/forum_notifications?user_id=eq.{uid}&read=eq.false"), Some(token), Some(json!({"read": true})), &[("Prefer", "return=minimal")], false).await;
    json_status(StatusCode::OK, json!({"ok": true}))
}

async fn dm_threads(state: &AppState, token: &str, uid: &str) -> Response {
    let Ok(r) = state.sb.get(&format!("/rest/v1/forum_dms?select=sender,sender_slug,sender_name,recipient,recipient_slug,recipient_name,body,read,created_at&or=(sender.eq.{uid},recipient.eq.{uid})&order=created_at.desc&limit=200"), Some(token)).await else {
        return json_status(StatusCode::OK, json!({"threads": [], "off": true}));
    };
    if !r.status().is_success() {
        return json_status(StatusCode::OK, json!({"threads": [], "off": true}));
    }
    let rows = state.sb.json_or_empty(r).await.as_array().cloned().unwrap_or_default();
    let mut by: HashMap<String, Value> = HashMap::new();
    for x in rows {
        let me = x.get("sender").and_then(Value::as_str) == Some(uid);
        let key = if me { x.get("recipient") } else { x.get("sender") }.and_then(Value::as_str).unwrap_or("").to_string();
        let entry = by.entry(key).or_insert_with(|| json!({
            "slug": if me { x.get("recipient_slug") } else { x.get("sender_slug") },
            "name": if me { x.get("recipient_name") } else { x.get("sender_name") },
            "last": x.get("body").and_then(Value::as_str).unwrap_or("").chars().take(80).collect::<String>(),
            "mine": me,
            "at": x.get("created_at"),
            "unread": 0
        }));
        if !me && x.get("read").and_then(Value::as_bool) != Some(true) {
            let n = entry.get("unread").and_then(Value::as_i64).unwrap_or(0) + 1;
            entry["unread"] = json!(n);
        }
    }
    json_status(StatusCode::OK, json!({"threads": by.into_values().collect::<Vec<_>>()}))
}

async fn dm_thread(state: &AppState, token: &str, uid: &str, slug: &str) -> Response {
    let slug = norm_slug(slug);
    let Ok(pr) = state.sb.get(&format!("/rest/v1/profiles?select=*&slug=eq.{}", enc(&slug)), None).await else {
        return err(StatusCode::SERVICE_UNAVAILABLE, "Could not load messages.");
    };
    let Some(other) = state.sb.json_or_empty(pr).await.as_array().and_then(|a| a.first()).cloned() else {
        return err(StatusCode::NOT_FOUND, "No member has that link.");
    };
    let other_id = other.get("id").and_then(Value::as_str).unwrap_or("");
    if other_id == uid {
        return err(StatusCode::BAD_REQUEST, "You cannot message yourself.");
    }
    let op = unpack_row(&other);
    let path = format!("/rest/v1/forum_dms?select=id,sender,body,created_at&or=(and(sender.eq.{uid},recipient.eq.{other_id}),and(sender.eq.{other_id},recipient.eq.{uid}))&order=created_at.asc&limit=200");
    let Ok(r) = state.sb.get(&path, Some(token)).await else {
        return err(StatusCode::SERVICE_UNAVAILABLE, "Messages are not set up yet.");
    };
    if !r.status().is_success() {
        return err(StatusCode::SERVICE_UNAVAILABLE, "Messages are not set up yet. Run the part-2 SQL in Supabase.");
    }
    let rows = state.sb.json_or_empty(r).await.as_array().cloned().unwrap_or_default();
    let _ = state.sb.call(reqwest::Method::PATCH, &format!("/rest/v1/forum_dms?recipient=eq.{uid}&sender=eq.{other_id}&read=eq.false"), Some(token), Some(json!({"read": true})), &[("Prefer", "return=minimal")], false).await;
    let messages: Vec<Value> = rows.iter().map(|x| json!({"id": x.get("id"), "mine": x.get("sender").and_then(Value::as_str) == Some(uid), "body": x.get("body"), "at": x.get("created_at")})).collect();
    json_status(StatusCode::OK, json!({"with": {"slug": op.slug(), "name": op.name()}, "messages": messages}))
}

async fn dm_send(state: &AppState, token: &str, uid: &str, slug: &str, body: &Bytes) -> Response {
    let text = parse_json(body).get("body").and_then(Value::as_str).unwrap_or("").trim().chars().take(1000).collect::<String>();
    if text.is_empty() {
        return err(StatusCode::BAD_REQUEST, "Write a message first.");
    }
    let (name, my_slug) = who(state, token, uid).await;
    if my_slug.is_empty() {
        return err(StatusCode::BAD_REQUEST, "Claim your card link first, so people can reply to you.");
    }
    let slug = norm_slug(slug);
    let Ok(pr) = state.sb.get(&format!("/rest/v1/profiles?select=*&slug=eq.{}", enc(&slug)), None).await else {
        return err(StatusCode::NOT_FOUND, "No member has that link.");
    };
    let Some(other) = state.sb.json_or_empty(pr).await.as_array().and_then(|a| a.first()).cloned() else {
        return err(StatusCode::NOT_FOUND, "No member has that link.");
    };
    let other_id = other.get("id").and_then(Value::as_str).unwrap_or("");
    if other_id == uid {
        return err(StatusCode::BAD_REQUEST, "You cannot message yourself.");
    }
    let op = unpack_row(&other);
    match state.sb.call(reqwest::Method::POST, "/rest/v1/forum_dms", Some(token), Some(json!({
        "sender": uid, "sender_slug": my_slug, "sender_name": name,
        "recipient": other_id, "recipient_slug": op.slug(), "recipient_name": op.name(), "body": text
    })), &[("Prefer", "return=minimal")], false).await {
        Ok(r) if r.status().is_success() => json_status(StatusCode::OK, json!({"ok": true})),
        _ => err(StatusCode::TOO_MANY_REQUESTS, "Could not send. Has the part-2 SQL been run?"),
    }
}

pub async fn anon_inbox(state: &AppState, method: &Method, slug: Option<&str>, headers: &HeaderMap, body: &Bytes) -> Response {
    if method == Method::POST {
        let Some(slug) = slug else { return err(StatusCode::NOT_FOUND, "Card not found."); };
        let slug = norm_slug(slug);
        let b = parse_json(body);
        let text = b.get("text").and_then(Value::as_str).unwrap_or("").chars().take(500).collect::<String>();
        let mut drawing = b.get("drawing").and_then(Value::as_str).unwrap_or("").to_string();
        if drawing.len() > 60000 || !(drawing.starts_with("data:image/jpeg") || drawing.starts_with("data:image/png") || drawing.is_empty()) {
            drawing.clear();
        }
        if text.trim().is_empty() && drawing.is_empty() {
            return err(StatusCode::BAD_REQUEST, "Write or draw something first.");
        }
        let Ok(pr) = state.sb.get(&format!("/rest/v1/profiles?select=id&slug=eq.{}", enc(&slug)), None).await else {
            return err(StatusCode::NOT_FOUND, "Card not found.");
        };
        let Some(owner) = state.sb.json_or_empty(pr).await.as_array().and_then(|a| a.first()).and_then(|x| x.get("id")).and_then(Value::as_str).map(|s| s.to_string()) else {
            return err(StatusCode::NOT_FOUND, "Card not found.");
        };
        match state.sb.call(reqwest::Method::POST, "/rest/v1/anon_messages", None, Some(json!({"owner": owner, "body": text, "drawing": drawing})), &[("Prefer", "return=minimal")], false).await {
            Ok(r) if r.status().is_success() => json_status(StatusCode::OK, json!({"ok": true})),
            _ => err(StatusCode::SERVICE_UNAVAILABLE, "Could not send right now. Try again later."),
        }
    } else {
        let (token, _uid, _email, _owner) = match user_from(state, headers).await {
            Ok(v) => v,
            Err(r) => return r,
        };
        if method == Method::GET && slug.is_none() {
            match state.sb.get("/rest/v1/anon_messages?select=id,body,drawing,created_at&order=created_at.desc&limit=100", Some(&token)).await {
                Ok(r) if r.status().is_success() => json_status(StatusCode::OK, json!({"messages": state.sb.json_or_empty(r).await})),
                _ => err(StatusCode::SERVICE_UNAVAILABLE, "Could not load messages."),
            }
        } else if method == Method::DELETE {
            let id = slug.unwrap_or("");
            match state.sb.call(reqwest::Method::DELETE, &format!("/rest/v1/anon_messages?id=eq.{id}"), Some(&token), None, &[], false).await {
                Ok(r) if r.status().is_success() => json_status(StatusCode::OK, json!({"ok": true})),
                _ => err(StatusCode::SERVICE_UNAVAILABLE, "Could not delete."),
            }
        } else {
            err(StatusCode::NOT_FOUND, "Not supported")
        }
    }
}

fn uuid_ok(id: &str) -> bool {
    id.len() == 36 && id.chars().all(|c| c.is_ascii_hexdigit() || c == '-')
}

fn enc(s: &str) -> String {
    url::form_urlencoded::byte_serialize(s.as_bytes()).collect()
}
