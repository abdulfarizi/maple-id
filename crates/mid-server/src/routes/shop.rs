use super::{auth::user_from, parse_json};
use crate::{err, json_status, AppState};
use axum::{
    body::Bytes,
    http::{HeaderMap, Method, StatusCode},
    response::Response,
};
use mid_core::SUPABASE_URL;
use rand::seq::SliceRandom;
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::collections::HashMap;

pub async fn market(state: &AppState, query: &HashMap<String, String>) -> Response {
    let id = query.get("id").cloned().unwrap_or_default();
    if !id.is_empty() && !uuid_ok(&id) {
        return err(StatusCode::BAD_REQUEST, "Unknown product.");
    }
    let filter = if id.is_empty() { String::new() } else { format!("&id=eq.{id}") };
    let path = format!("/rest/v1/products?active=eq.true{filter}&select=id,title,description,price_ringgit,seller_id,sellers(slug,display_name,approved)&order=created_at.desc");
    let res = state.sb.call(reqwest::Method::GET, &path, None, None, &[], state.sb.service.is_some()).await;
    let Ok(r) = res else { return err(StatusCode::SERVICE_UNAVAILABLE, "Could not load the marketplace."); };
    if !r.status().is_success() {
        return err(StatusCode::SERVICE_UNAVAILABLE, "Could not load the marketplace.");
    }
    let rows = state.sb.json_or_empty(r).await.as_array().cloned().unwrap_or_default();
    let products: Vec<Value> = rows.into_iter().filter(|p| p.pointer("/sellers/approved").and_then(Value::as_bool) == Some(true)).map(|p| json!({
        "id": p.get("id"),
        "title": p.get("title"),
        "description": p.get("description"),
        "price": p.get("price_ringgit"),
        "sellerSlug": p.pointer("/sellers/slug"),
        "sellerName": p.pointer("/sellers/display_name"),
    })).collect();
    if !id.is_empty() && products.is_empty() {
        return err(StatusCode::NOT_FOUND, "This item is not available.");
    }
    json_status(StatusCode::OK, json!({"products": products}))
}

pub async fn create_order(state: &AppState, method: &Method, body: &Bytes) -> Response {
    if method != Method::POST {
        return err(StatusCode::METHOD_NOT_ALLOWED, "Method not allowed.");
    }
    if state.sb.service.is_none() {
        return err(StatusCode::SERVICE_UNAVAILABLE, "Marketplace checkout needs SUPABASE_SERVICE_ROLE_KEY on the server.");
    }
    let b = parse_json(body);
    let name = b.get("name").and_then(Value::as_str).unwrap_or("").trim().chars().take(80).collect::<String>();
    let email = b.get("email").and_then(Value::as_str).unwrap_or("").trim().chars().take(120).collect::<String>();
    let product_id = b.get("productId").and_then(Value::as_str).unwrap_or("");
    if name.is_empty() {
        return err(StatusCode::BAD_REQUEST, "Please enter your name.");
    }
    if !email.contains('@') {
        return err(StatusCode::BAD_REQUEST, "Please enter a valid email.");
    }
    if !uuid_ok(product_id) {
        return err(StatusCode::BAD_REQUEST, "Unknown product.");
    }
    expire_old(state).await;
    let path = format!("/rest/v1/products?id=eq.{product_id}&active=eq.true&select=id,title,price_ringgit,seller_id,sellers(approved,display_name,qr_url,contact_email)");
    let Ok(r) = state.sb.call(reqwest::Method::GET, &path, None, None, &[], true).await else {
        return err(StatusCode::NOT_FOUND, "This product is not available.");
    };
    let rows = state.sb.json_or_empty(r).await;
    let Some(product) = rows.as_array().and_then(|a| a.first()).cloned() else {
        return err(StatusCode::NOT_FOUND, "This product is not available.");
    };
    if product.pointer("/sellers/approved").and_then(Value::as_bool) != Some(true) {
        return err(StatusCode::NOT_FOUND, "This product is not available.");
    }
    let base = product.get("price_ringgit").and_then(Value::as_i64).unwrap_or(0) * 100;
    let mut sens: Vec<i64> = (1..=99).collect();
    sens.shuffle(&mut rand::thread_rng());
    for sen in sens.into_iter().take(20) {
        let amount = base + sen;
        let ins = state.sb.call(reqwest::Method::POST, "/rest/v1/orders?select=id,amount_cents,expires_at", None, Some(json!({
            "product_id": product.get("id"),
            "seller_id": product.get("seller_id"),
            "buyer_name": name,
            "buyer_email": email,
            "amount_cents": amount
        })), &[("Prefer", "return=representation")], true).await;
        if let Ok(r) = ins {
            if r.status().is_success() {
                let rows = state.sb.json_or_empty(r).await;
                let row = rows.as_array().and_then(|a| a.first()).cloned().unwrap_or(json!({}));
                let cents = row.get("amount_cents").and_then(Value::as_i64).unwrap_or(amount);
                let order_id = row.get("id").and_then(Value::as_str).unwrap_or("").to_string();
                let amount_text = format!("RM {:.2}", cents as f64 / 100.0);
                send_mail(state, &email, &format!("Order {order_id}"), &format!("<p>Your order is placed. Pay <strong>{amount_text}</strong>.</p>")).await;
                return json_status(StatusCode::CREATED, json!({
                    "orderId": order_id,
                    "amountCents": cents,
                    "amountText": amount_text,
                    "expiresAt": row.get("expires_at"),
                    "productTitle": product.get("title"),
                    "sellerName": product.pointer("/sellers/display_name"),
                    "qrUrl": product.pointer("/sellers/qr_url"),
                }));
            }
            if r.status().as_u16() != 409 {
                return err(StatusCode::INTERNAL_SERVER_ERROR, "Could not create the order. Please try again.");
            }
        }
    }
    err(StatusCode::SERVICE_UNAVAILABLE, "Too many orders right now. Please try again in a minute.")
}

pub async fn get_order(state: &AppState, query: &HashMap<String, String>) -> Response {
    let id = query.get("id").cloned().unwrap_or_default();
    if !uuid_ok(&id) {
        return err(StatusCode::BAD_REQUEST, "Unknown order.");
    }
    if state.sb.service.is_none() {
        return err(StatusCode::SERVICE_UNAVAILABLE, "Order lookup needs the server key.");
    }
    let Ok(r) = state.sb.call(reqwest::Method::GET, &format!("/rest/v1/orders?id=eq.{id}&select=status,expires_at,product_id,products(file_path,title)"), None, None, &[], true).await else {
        return err(StatusCode::NOT_FOUND, "Order not found.");
    };
    let Some(order) = state.sb.json_or_empty(r).await.as_array().and_then(|a| a.first()).cloned() else {
        return err(StatusCode::NOT_FOUND, "Order not found.");
    };
    let mut out = json!({"status": order.get("status"), "expiresAt": order.get("expires_at")});
    if order.get("status").and_then(Value::as_str) != Some("paid") {
        return json_status(StatusCode::OK, out);
    }
    let file = order.pointer("/products/file_path").and_then(Value::as_str).unwrap_or("");
    let signed = sign_file(state, file, 300).await;
    if signed.is_empty() {
        return err(StatusCode::INTERNAL_SERVER_ERROR, "Could not prepare the download. Please contact the seller.");
    }
    out["downloadUrl"] = json!(signed);
    out["title"] = order.pointer("/products/title").cloned().unwrap_or(json!(""));
    json_status(StatusCode::OK, out)
}

pub async fn manage(state: &AppState, method: &Method, headers: &HeaderMap, query: &HashMap<String, String>, body: &Bytes) -> Response {
    let (token, uid, _, _) = match user_from(state, headers).await {
        Ok(v) => v,
        Err(r) => return r,
    };
    let _ = token;
    if state.sb.service.is_none() {
        return err(StatusCode::SERVICE_UNAVAILABLE, "Seller tools need SUPABASE_SERVICE_ROLE_KEY on the server.");
    }
    let Ok(sr) = state.sb.call(reqwest::Method::GET, &format!("/rest/v1/sellers?user_id=eq.{uid}&approved=eq.true&select=id,slug,display_name"), None, None, &[], true).await else {
        return err(StatusCode::FORBIDDEN, "Your seller account is not set up.");
    };
    let Some(seller) = state.sb.json_or_empty(sr).await.as_array().and_then(|a| a.first()).cloned() else {
        return err(StatusCode::FORBIDDEN, "Your seller account is not set up.");
    };
    let seller_id = seller.get("id").and_then(Value::as_str).unwrap_or("");
    if method == Method::GET {
        let Ok(r) = state.sb.call(reqwest::Method::GET, &format!("/rest/v1/products?seller_id=eq.{seller_id}&select=id,title,description,price_ringgit,file_path,active,created_at&order=created_at.desc"), None, None, &[], true).await else {
            return err(StatusCode::SERVICE_UNAVAILABLE, "Could not load your items.");
        };
        return json_status(StatusCode::OK, json!({"seller": seller, "products": state.sb.json_or_empty(r).await}));
    }
    let b = parse_json(body);
    if method == Method::POST {
        let title = b.get("title").and_then(Value::as_str).unwrap_or("").trim().chars().take(80).collect::<String>();
        let file_path = b.get("file_path").and_then(Value::as_str).unwrap_or("").trim();
        let price = b.get("price_ringgit").and_then(Value::as_i64).or_else(|| b.get("price_ringgit").and_then(Value::as_str).and_then(|s| s.parse().ok())).unwrap_or(0);
        if title.is_empty() {
            return err(StatusCode::BAD_REQUEST, "Give the item a title.");
        }
        if price < 1 {
            return err(StatusCode::BAD_REQUEST, "Price must be a whole number of ringgit (1 or more).");
        }
        if file_path.is_empty() || file_path.contains("..") {
            return err(StatusCode::BAD_REQUEST, "Upload a file first.");
        }
        let ins = state.sb.call(reqwest::Method::POST, "/rest/v1/products?select=id,title,description,price_ringgit,file_path,active", None, Some(json!({
            "seller_id": seller_id,
            "title": title,
            "description": b.get("description").and_then(Value::as_str).unwrap_or("").chars().take(400).collect::<String>(),
            "price_ringgit": price,
            "file_path": file_path,
            "active": b.get("active").and_then(Value::as_bool).unwrap_or(true)
        })), &[("Prefer", "return=representation")], true).await;
        return match ins {
            Ok(r) if r.status().is_success() => {
                let rows = state.sb.json_or_empty(r).await;
                json_status(StatusCode::CREATED, json!({"product": rows.as_array().and_then(|a| a.first())}))
            }
            _ => err(StatusCode::BAD_REQUEST, "Could not save the item."),
        };
    }
    if method == Method::PATCH {
        let id = query.get("id").cloned().unwrap_or_default();
        if !uuid_ok(&id) {
            return err(StatusCode::BAD_REQUEST, "Unknown item.");
        }
        let mut patch = serde_json::Map::new();
        if let Some(t) = b.get("title").and_then(Value::as_str) {
            patch.insert("title".into(), json!(t.trim().chars().take(80).collect::<String>()));
        }
        if let Some(t) = b.get("description").and_then(Value::as_str) {
            patch.insert("description".into(), json!(t.trim().chars().take(400).collect::<String>()));
        }
        if let Some(p) = b.get("price_ringgit") {
            let price = p.as_i64().or_else(|| p.as_str().and_then(|s| s.parse().ok())).unwrap_or(0);
            if price < 1 {
                return err(StatusCode::BAD_REQUEST, "Price must be a whole number of ringgit (1 or more).");
            }
            patch.insert("price_ringgit".into(), json!(price));
        }
        if let Some(a) = b.get("active") {
            patch.insert("active".into(), json!(a.as_bool().unwrap_or(a.as_str() == Some("true"))));
        }
        let up = state.sb.call(reqwest::Method::PATCH, &format!("/rest/v1/products?id=eq.{id}&seller_id=eq.{seller_id}&select=id,title,description,price_ringgit,file_path,active"), None, Some(Value::Object(patch)), &[("Prefer", "return=representation")], true).await;
        return match up {
            Ok(r) if r.status().is_success() => {
                let rows = state.sb.json_or_empty(r).await;
                if rows.as_array().map(|a| a.is_empty()).unwrap_or(true) {
                    err(StatusCode::NOT_FOUND, "That item was not found.")
                } else {
                    json_status(StatusCode::OK, json!({"product": rows.as_array().and_then(|a| a.first())}))
                }
            }
            _ => err(StatusCode::BAD_REQUEST, "Could not save."),
        };
    }
    err(StatusCode::METHOD_NOT_ALLOWED, "Method not allowed.")
}

pub async fn payment_notify(state: &AppState, method: &Method, headers: &HeaderMap, body: &Bytes) -> Response {
    if method != Method::POST {
        return err(StatusCode::METHOD_NOT_ALLOWED, "Method not allowed.");
    }
    let secret = headers.get("x-webhook-secret").and_then(|v| v.to_str().ok()).unwrap_or("");
    if secret.is_empty() || state.sb.service.is_none() {
        return err(StatusCode::UNAUTHORIZED, "Unauthorized.");
    }
    let hash = hex::encode(Sha256::digest(secret.as_bytes()));
    let Ok(sr) = state.sb.call(reqwest::Method::GET, &format!("/rest/v1/sellers?webhook_secret_hash=eq.{hash}&approved=eq.true&select=id"), None, None, &[], true).await else {
        return err(StatusCode::UNAUTHORIZED, "Unauthorized.");
    };
    let Some(seller) = state.sb.json_or_empty(sr).await.as_array().and_then(|a| a.first()).cloned() else {
        return err(StatusCode::UNAUTHORIZED, "Unauthorized.");
    };
    let seller_id = seller.get("id").and_then(Value::as_str).unwrap_or("");
    let text = parse_json(body).get("text").and_then(Value::as_str).unwrap_or("").chars().take(2000).collect::<String>();
    if text.is_empty() {
        return err(StatusCode::BAD_REQUEST, "Missing text.");
    }
    let amount = parse_amount(&text);
    let mut matched = None;
    if let Some(amount) = amount {
        expire_old(state).await;
        let now = chrono::Utc::now().to_rfc3339();
        if let Ok(r) = state.sb.call(reqwest::Method::GET, &format!("/rest/v1/orders?status=eq.pending&seller_id=eq.{seller_id}&amount_cents=eq.{amount}&expires_at=gt.{}&select=id,buyer_name", enc(&now)), None, None, &[], true).await {
            if let Some(order) = state.sb.json_or_empty(r).await.as_array().and_then(|a| a.first()).cloned() {
                let hay = format!(" {} ", normalise(&text));
                let name = order.get("buyer_name").and_then(Value::as_str).unwrap_or("");
                let found = normalise(name).split(' ').filter(|p| p.len() >= 3).any(|p| hay.contains(&format!(" {p} ")));
                if found {
                    let id = order.get("id").and_then(Value::as_str).unwrap_or("");
                    if let Ok(upd) = state.sb.call(reqwest::Method::PATCH, &format!("/rest/v1/orders?id=eq.{id}&status=eq.pending"), None, Some(json!({"status": "paid", "paid_at": chrono::Utc::now().to_rfc3339()})), &[("Prefer", "return=representation")], true).await {
                        if state.sb.json_or_empty(upd).await.as_array().map(|a| !a.is_empty()).unwrap_or(false) {
                            matched = Some(id.to_string());
                        }
                    }
                }
            }
        }
    }
    let _ = state.sb.call(reqwest::Method::POST, "/rest/v1/payment_events", None, Some(json!({
        "seller_id": seller_id, "raw_text": text, "amount_cents": amount, "matched_order_id": matched
    })), &[("Prefer", "return=minimal")], true).await;
    json_status(StatusCode::OK, json!({"ok": true, "matched": matched.is_some()}))
}

async fn expire_old(state: &AppState) {
    let now = chrono::Utc::now().to_rfc3339();
    let _ = state.sb.call(reqwest::Method::PATCH, &format!("/rest/v1/orders?status=eq.pending&expires_at=lt.{}", enc(&now)), None, Some(json!({"status": "expired"})), &[("Prefer", "return=minimal")], true).await;
}

async fn sign_file(state: &AppState, file: &str, seconds: i64) -> String {
    if file.is_empty() {
        return String::new();
    }
    let key = state.sb.service.as_deref().unwrap_or("");
    let path = file.split('/').map(|p| enc(p)).collect::<Vec<_>>().join("/");
    let Ok(r) = state.sb.http.post(format!("{SUPABASE_URL}/storage/v1/object/sign/digital-goods/{path}"))
        .header("apikey", key)
        .header("authorization", format!("Bearer {key}"))
        .json(&json!({"expiresIn": seconds}))
        .send().await else { return String::new(); };
    let d: Value = r.json().await.unwrap_or(json!({}));
    d.get("signedURL").and_then(Value::as_str).map(|s| format!("{SUPABASE_URL}/storage/v1{s}")).unwrap_or_default()
}

async fn send_mail(state: &AppState, to: &str, subject: &str, html: &str) {
    let key = std::env::var("RESEND_API_KEY").unwrap_or_default();
    let from = std::env::var("MAIL_FROM").unwrap_or_default();
    if key.is_empty() || from.is_empty() || to.is_empty() {
        return;
    }
    let _ = state.sb.http.post("https://api.resend.com/emails")
        .bearer_auth(key)
        .json(&json!({"from": from, "to": [to], "subject": subject, "html": html}))
        .send().await;
}

fn parse_amount(text: &str) -> Option<i64> {
    let re = regex::Regex::new(r"(?i)RM\s?([0-9]{1,3}(?:,[0-9]{3})*|[0-9]+)\.([0-9]{2})").ok()?;
    let c = re.captures(text)?;
    let ringgit: i64 = c[1].replace(',', "").parse().ok()?;
    let sen: i64 = c[2].parse().ok()?;
    Some(ringgit * 100 + sen)
}

fn normalise(s: &str) -> String {
    s.to_lowercase().chars().map(|c| if c.is_ascii_alphanumeric() { c } else { ' ' }).collect::<String>().split_whitespace().collect::<Vec<_>>().join(" ")
}

fn uuid_ok(id: &str) -> bool {
    id.len() == 36 && id.chars().all(|c| c.is_ascii_hexdigit() || c == '-')
}

fn enc(s: &str) -> String {
    url::form_urlencoded::byte_serialize(s.as_bytes()).collect()
}
