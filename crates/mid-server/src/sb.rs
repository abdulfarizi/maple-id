use mid_core::{SUPABASE_KEY, SUPABASE_URL};
use reqwest::{Client, Method, Response};
use serde_json::Value;

#[derive(Clone)]
pub struct Sb {
    pub http: Client,
    pub service: Option<String>,
}

impl Sb {
    pub fn new() -> Self {
        Self {
            http: Client::builder()
                .user_agent("M-ID/1.0")
                .build()
                .expect("http client"),
            service: std::env::var("SUPABASE_SERVICE_ROLE_KEY").ok().filter(|s| !s.is_empty()),
        }
    }

    pub fn anon_key(&self) -> &str {
        SUPABASE_KEY
    }

    pub async fn call(
        &self,
        method: Method,
        path: &str,
        token: Option<&str>,
        body: Option<Value>,
        extra: &[(&str, &str)],
        service: bool,
    ) -> Result<Response, reqwest::Error> {
        let key = if service {
            self.service.as_deref().unwrap_or(SUPABASE_KEY)
        } else {
            SUPABASE_KEY
        };
        let bearer = if service {
            self.service.as_deref().unwrap_or(token.unwrap_or(SUPABASE_KEY))
        } else {
            token.unwrap_or(SUPABASE_KEY)
        };
        let mut req = self
            .http
            .request(method, format!("{SUPABASE_URL}{path}"))
            .header("apikey", key)
            .header("authorization", format!("Bearer {bearer}"))
            .header("content-type", "application/json");
        for (k, v) in extra {
            req = req.header(*k, *v);
        }
        if let Some(body) = body {
            req = req.json(&body);
        }
        req.send().await
    }

    pub async fn get(&self, path: &str, token: Option<&str>) -> Result<Response, reqwest::Error> {
        self.call(Method::GET, path, token, None, &[], false).await
    }

    pub async fn json_or_empty(&self, res: Response) -> Value {
        res.json::<Value>().await.unwrap_or(Value::Null)
    }
}
