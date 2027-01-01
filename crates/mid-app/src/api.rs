use crate::store::{load_api_base, Session};
use serde_json::{json, Value};

#[derive(Clone)]
pub struct Api {
    pub base: String,
    client: reqwest::Client,
}

#[derive(Clone, Debug)]
pub struct ApiError {
    pub message: String,
}

impl Api {
    pub fn new() -> Self {
        Self {
            base: load_api_base(),
            client: reqwest::Client::new(),
        }
    }

    pub async fn get(&self, path: &str, session: Option<&Session>) -> Result<Value, ApiError> {
        self.send(reqwest::Method::GET, path, session, None).await
    }

    pub async fn post(&self, path: &str, session: Option<&Session>, body: Value) -> Result<Value, ApiError> {
        self.send(reqwest::Method::POST, path, session, Some(body)).await
    }

    pub async fn put(&self, path: &str, session: Option<&Session>, body: Value) -> Result<Value, ApiError> {
        self.send(reqwest::Method::PUT, path, session, Some(body)).await
    }

    pub async fn delete(&self, path: &str, session: Option<&Session>) -> Result<Value, ApiError> {
        self.send(reqwest::Method::DELETE, path, session, None).await
    }

    async fn send(&self, method: reqwest::Method, path: &str, session: Option<&Session>, body: Option<Value>) -> Result<Value, ApiError> {
        let url = format!("{}{path}", self.base.trim_end_matches('/'));
        let method_name = method.as_str().to_string();
        let bridge_body = body.clone();
        let mut req = self.client.request(method, url);
        if let Some(s) = session {
            req = req.bearer_auth(&s.access_token);
        }
        if let Some(body) = body {
            req = req.json(&body);
        }
        let res = req.send().await;
        let needs_bridge = match &res {
            Ok(response) => {
                let kind = response.headers().get(reqwest::header::CONTENT_TYPE).and_then(|v| v.to_str().ok()).unwrap_or("");
                !kind.contains("json")
            }
            Err(_) => true,
        };
        if needs_bridge {
            return crate::bridge::handle(&method_name, path, session, bridge_body).await;
        }
        let res = res.unwrap();
        let status = res.status();
        let data = res.json::<Value>().await.unwrap_or(json!({}));
        if status.is_success() {
            Ok(data)
        } else if data.get("error").is_none() && data.get("msg").is_none() {
            crate::bridge::handle(&method_name, path, session, bridge_body).await
        } else {
            let message = data.get("error").or(data.get("msg")).and_then(Value::as_str).unwrap_or("Something went wrong.").to_string();
            Err(ApiError { message })
        }
    }
}

pub fn text(v: &Value, key: &str) -> String {
    v.get(key).and_then(Value::as_str).unwrap_or("").to_string()
}

pub fn num(v: &Value, key: &str) -> i64 {
    v.get(key).and_then(Value::as_i64).unwrap_or(0)
}
