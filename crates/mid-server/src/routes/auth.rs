use super::{bearer, parse_json};
use crate::{err, json_status, AppState};
use axum::{
    body::Bytes,
    http::{HeaderMap, Method, StatusCode},
    response::Response,
};
use mid_core::{is_owner_email, norm_slug, slug_problem, SUPABASE_URL};
use serde_json::{json, Value};

pub async fn handle(state: &AppState, method: &Method, rest: &[&str], headers: &HeaderMap, body: &Bytes) -> Response {
    match (method, rest) {
        (&Method::POST, ["signup"]) => signup(state, body).await,
        (&Method::POST, ["login"]) => login(state, body).await,
        (&Method::POST, ["refresh"]) => refresh(state, body).await,
        (&Method::POST, ["recover"]) => recover(state, body).await,
        (&Method::POST, ["logout"]) => logout(state, headers).await,
        (&Method::GET, ["google"]) => google(),
        _ => err(StatusCode::NOT_FOUND, "Not supported"),
    }
}

async fn signup(state: &AppState, body: &Bytes) -> Response {
    let b = parse_json(body);
    let email = b.get("email").and_then(Value::as_str).unwrap_or("").trim().to_lowercase();
    let password = b.get("password").and_then(Value::as_str).unwrap_or("");
    let name = b.get("name").and_then(Value::as_str).unwrap_or("").trim();
    let slug = if is_owner_email(&email) { "maple".to_string() } else { norm_slug(b.get("slug").and_then(Value::as_str).unwrap_or("")) };
    if !is_owner_email(&email) {
        if let Some(problem) = slug_problem(&slug, false) {
            return err(StatusCode::BAD_REQUEST, &problem);
        }
        if let Ok(res) = state.sb.get(&format!("/rest/v1/profiles?select=id&slug=eq.{}", urlencoding(&slug)), None).await {
            if res.status().is_success() {
                let rows = state.sb.json_or_empty(res).await;
                if rows.as_array().map(|a| !a.is_empty()).unwrap_or(false) {
                    return err(StatusCode::CONFLICT, "Already claimed. Choose another.");
                }
            }
        }
    }
    let res = state
        .sb
        .call(
            reqwest::Method::POST,
            "/auth/v1/signup",
            None,
            Some(json!({"email": email, "password": password, "data": {"full_name": name, "digital_slug": slug}})),
            &[],
            false,
        )
        .await;
    match res {
        Ok(r) if r.status().is_success() => {
            let d = state.sb.json_or_empty(r).await;
            json_status(StatusCode::OK, d)
        }
        Ok(r) => {
            let status = StatusCode::from_u16(r.status().as_u16()).unwrap_or(StatusCode::BAD_REQUEST);
            let d = state.sb.json_or_empty(r).await;
            let msg = d.get("msg").or(d.get("error_description")).or(d.get("message")).and_then(Value::as_str).unwrap_or("Sign-up failed. Please try again.");
            err(status, msg)
        }
        Err(_) => err(StatusCode::SERVICE_UNAVAILABLE, "Could not reach the server. Check your connection and try again."),
    }
}

async fn login(state: &AppState, body: &Bytes) -> Response {
    let b = parse_json(body);
    let email = b.get("email").and_then(Value::as_str).unwrap_or("").trim().to_lowercase();
    let password = b.get("password").and_then(Value::as_str).unwrap_or("");
    token_grant(state, "/auth/v1/token?grant_type=password", json!({"email": email, "password": password})).await
}

async fn refresh(state: &AppState, body: &Bytes) -> Response {
    let b = parse_json(body);
    let refresh = b.get("refresh_token").and_then(Value::as_str).unwrap_or("");
    token_grant(state, "/auth/v1/token?grant_type=refresh_token", json!({"refresh_token": refresh})).await
}

async fn token_grant(state: &AppState, path: &str, body: Value) -> Response {
    match state.sb.call(reqwest::Method::POST, path, None, Some(body), &[], false).await {
        Ok(r) if r.status().is_success() => json_status(StatusCode::OK, state.sb.json_or_empty(r).await),
        Ok(r) => {
            let d = state.sb.json_or_empty(r).await;
            let msg = d.get("msg").or(d.get("error_description")).or(d.get("message")).and_then(Value::as_str).unwrap_or("Login failed.");
            err(StatusCode::UNAUTHORIZED, msg)
        }
        Err(_) => err(StatusCode::SERVICE_UNAVAILABLE, "Could not reach the server."),
    }
}

async fn recover(state: &AppState, body: &Bytes) -> Response {
    let b = parse_json(body);
    let email = b.get("email").and_then(Value::as_str).unwrap_or("").trim().to_lowercase();
    let origin = std::env::var("MID_ORIGIN").unwrap_or_else(|_| mid_core::SITE_ORIGIN.into());
    let _ = state
        .sb
        .call(
            reqwest::Method::POST,
            &format!("/auth/v1/recover?redirect_to={}", urlencoding(&origin)),
            None,
            Some(json!({"email": email})),
            &[],
            false,
        )
        .await;
    json_status(StatusCode::OK, json!({}))
}

async fn logout(state: &AppState, headers: &HeaderMap) -> Response {
    if let Some(token) = bearer(headers) {
        let _ = state.sb.call(reqwest::Method::POST, "/auth/v1/logout", Some(&token), None, &[], false).await;
    }
    json_status(StatusCode::OK, json!({}))
}

fn google() -> Response {
    let origin = std::env::var("MID_ORIGIN").unwrap_or_else(|_| mid_core::SITE_ORIGIN.into());
    let url = format!("{SUPABASE_URL}/auth/v1/authorize?provider=google&redirect_to={}", urlencoding(&format!("{origin}/")));
    json_status(StatusCode::OK, json!({ "url": url }))
}

pub async fn user_from(state: &AppState, headers: &HeaderMap) -> Result<(String, String, String, bool), Response> {
    let token = bearer(headers).ok_or_else(|| err(StatusCode::UNAUTHORIZED, "Please log in."))?;
    let res = state
        .sb
        .call(reqwest::Method::GET, "/auth/v1/user", Some(&token), None, &[], false)
        .await
        .map_err(|_| err(StatusCode::SERVICE_UNAVAILABLE, "Could not reach the server."))?;
    if !res.status().is_success() {
        return Err(err(StatusCode::UNAUTHORIZED, "Your login has expired. Please log in again."));
    }
    let user = state.sb.json_or_empty(res).await;
    let uid = user.get("id").and_then(Value::as_str).unwrap_or("").to_string();
    let email = user.get("email").and_then(Value::as_str).unwrap_or("").to_lowercase();
    if uid.is_empty() {
        return Err(err(StatusCode::UNAUTHORIZED, "Please log in."));
    }
    let owner = is_owner_email(&email);
    Ok((token, uid, email, owner))
}

fn urlencoding(s: &str) -> String {
    url::form_urlencoded::byte_serialize(s.as_bytes()).collect()
}
