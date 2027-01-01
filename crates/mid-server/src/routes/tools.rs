use crate::{err, json_status, AppState};
use axum::{http::StatusCode, response::Response};
use mid_core::links::{clean_spotify, clean_youtube, youtube_id};
use regex::Regex;
use serde_json::{json, Value};
use std::collections::HashMap;
use std::sync::Mutex;

static SPOTIFY: Mutex<Option<(String, i64)>> = Mutex::new(None);

pub async fn yt_meta(state: &AppState, query: &HashMap<String, String>) -> Response {
    let id = youtube_id(query.get("url").map(String::as_str).unwrap_or(""));
    if id.is_empty() {
        return err(StatusCode::BAD_REQUEST, "Not a YouTube link.");
    }
    let url = format!("https://www.youtube.com/watch?v={id}");
    let oembed = format!("https://www.youtube.com/oembed?format=json&url={}", enc(&url));
    let Ok(r) = state.sb.http.get(&oembed).send().await else {
        return err(StatusCode::BAD_GATEWAY, "Couldn't reach YouTube.");
    };
    if !r.status().is_success() {
        return err(StatusCode::NOT_FOUND, "That video isn't available or can't be embedded.");
    }
    let d: Value = r.json().await.unwrap_or(json!({}));
    let title = d.get("title").and_then(Value::as_str).unwrap_or("").to_string();
    let author = d.get("author_name").and_then(Value::as_str).unwrap_or("").replace(" - Topic", "").trim_end_matches("VEVO").to_string();
    let cover = find_cover(state, &title, &author).await;
    let art = cover.as_ref().and_then(|c| c.get("art")).and_then(Value::as_str).map(|s| s.to_string()).unwrap_or_else(|| format!("https://i.ytimg.com/vi/{id}/hqdefault.jpg"));
    json_status(StatusCode::OK, json!({
        "id": id, "url": url, "title": title, "artist": author,
        "songTitle": cover.as_ref().and_then(|c| c.get("title")).cloned().unwrap_or(json!("")),
        "songArtist": cover.as_ref().and_then(|c| c.get("artist")).cloned().unwrap_or(json!("")),
        "album": cover.as_ref().and_then(|c| c.get("album")).cloned().unwrap_or(json!("")),
        "durationMs": cover.as_ref().and_then(|c| c.get("durationMs")).cloned().unwrap_or(json!(0)),
        "cover": cover.as_ref().and_then(|c| c.get("art")).cloned().unwrap_or(json!("")),
        "art": art, "source": "oembed"
    }))
}

pub async fn spotify_meta(state: &AppState, query: &HashMap<String, String>) -> Response {
    let raw = query.get("url").map(String::as_str).unwrap_or("");
    let url = clean_spotify(raw);
    if url.is_empty() || url.contains("youtube.com") {
        return err(StatusCode::BAD_REQUEST, "Not a Spotify track, album, playlist or episode link.");
    }
    let parts: Vec<&str> = url.trim_start_matches("https://open.spotify.com/").split('/').collect();
    if parts.len() < 2 {
        return err(StatusCode::BAD_REQUEST, "Not a Spotify link.");
    }
    if let Some(token) = spotify_token(state).await {
        let api = format!("https://api.spotify.com/v1/{}s/{}", parts[0], parts[1]);
        if let Ok(r) = state.sb.http.get(api).bearer_auth(&token).send().await {
            if r.status().is_success() {
                let d: Value = r.json().await.unwrap_or(json!({}));
                let imgs = d.pointer("/album/images").or_else(|| d.get("images")).cloned().unwrap_or(json!([]));
                let art = imgs.as_array().and_then(|a| a.first()).and_then(|x| x.get("url")).and_then(Value::as_str).unwrap_or("");
                let artist = d.get("artists").and_then(Value::as_array).map(|a| a.iter().filter_map(|x| x.get("name").and_then(Value::as_str)).collect::<Vec<_>>().join(", ")).unwrap_or_default();
                return json_status(StatusCode::OK, json!({
                    "url": url, "type": parts[0], "title": d.get("name").and_then(Value::as_str).unwrap_or(""),
                    "artist": artist, "art": art, "album": d.pointer("/album/name").and_then(Value::as_str).unwrap_or(""),
                    "durationMs": d.get("duration_ms").and_then(Value::as_i64).unwrap_or(0), "source": "spotify-api"
                }));
            }
        }
    }
    let oembed = format!("https://open.spotify.com/oembed?url={}", enc(&url));
    match state.sb.http.get(oembed).send().await {
        Ok(r) if r.status().is_success() => {
            let d: Value = r.json().await.unwrap_or(json!({}));
            json_status(StatusCode::OK, json!({
                "url": url, "type": parts[0], "title": d.get("title").and_then(Value::as_str).unwrap_or(""),
                "artist": "", "art": d.get("thumbnail_url").and_then(Value::as_str).unwrap_or(""), "durationMs": 0, "source": "oembed"
            }))
        }
        _ => err(StatusCode::BAD_GATEWAY, "Spotify could not be reached."),
    }
}

pub fn spotify_config() -> Response {
    json_status(StatusCode::OK, json!({"clientId": std::env::var("SPOTIFY_CLIENT_ID").unwrap_or_default()}))
}

pub async fn album_tracks(state: &AppState, query: &HashMap<String, String>) -> Response {
    let raw = query.get("url").map(String::as_str).unwrap_or("").trim().to_string();
    let sp = Regex::new(r"(?i)^https?://open\.spotify\.com/(?:intl-[a-z]{2,5}/)?(?:embed/)?(album|playlist)/([A-Za-z0-9]{22})").unwrap();
    if let Some(c) = sp.captures(&raw) {
        let Some(token) = spotify_token(state).await else {
            return err(StatusCode::NOT_IMPLEMENTED, "Splitting Spotify albums needs SPOTIFY_CLIENT_ID and SPOTIFY_CLIENT_SECRET set on the server.");
        };
        let kind = c[1].to_lowercase();
        let id = &c[2];
        if kind == "album" {
            let Ok(r) = state.sb.http.get(format!("https://api.spotify.com/v1/albums/{id}")).bearer_auth(&token).send().await else {
                return err(StatusCode::BAD_GATEWAY, "Spotify did not return that album.");
            };
            if !r.status().is_success() {
                return err(StatusCode::NOT_FOUND, "Spotify did not return that album.");
            }
            let d: Value = r.json().await.unwrap_or(json!({}));
            let art = d.pointer("/images/0/url").and_then(Value::as_str).unwrap_or("");
            let tracks: Vec<Value> = d.pointer("/tracks/items").and_then(Value::as_array).cloned().unwrap_or_default().into_iter().take(50).filter_map(|x| {
                let tid = x.get("id").and_then(Value::as_str)?;
                Some(json!({
                    "url": format!("https://open.spotify.com/track/{tid}"),
                    "title": x.get("name").and_then(Value::as_str).unwrap_or(""),
                    "artist": x.get("artists").and_then(Value::as_array).map(|a| a.iter().filter_map(|n| n.get("name").and_then(Value::as_str)).collect::<Vec<_>>().join(", ")).unwrap_or_default(),
                    "art": art,
                    "durationMs": x.get("duration_ms").and_then(Value::as_i64).unwrap_or(0)
                }))
            }).collect();
            return json_status(StatusCode::OK, json!({"kind": kind, "title": d.get("name"), "tracks": tracks}));
        }
        return err(StatusCode::BAD_REQUEST, "Playlist splitting needs a Spotify playlist that this app can read.");
    }
    let list = url::Url::parse(&if raw.starts_with("http") { raw.clone() } else { format!("https://{raw}") }).ok().and_then(|u| u.query_pairs().find(|(k, _)| k == "list").map(|(_, v)| v.to_string())).unwrap_or_default();
    if list.is_empty() {
        let _ = clean_youtube(&raw);
        return err(StatusCode::BAD_REQUEST, "Use a Spotify album or playlist link, or a YouTube playlist link.");
    }
    let key = std::env::var("YOUTUBE_API_KEY").unwrap_or_default();
    if key.is_empty() {
        return err(StatusCode::NOT_IMPLEMENTED, "Splitting YouTube playlists needs a YOUTUBE_API_KEY set on the server.");
    }
    let api = format!("https://www.googleapis.com/youtube/v3/playlistItems?part=snippet,status&maxResults=50&playlistId={}&key={}", enc(&list), enc(&key));
    match state.sb.http.get(api).send().await {
        Ok(r) if r.status().is_success() => {
            let d: Value = r.json().await.unwrap_or(json!({}));
            let tracks: Vec<Value> = d.get("items").and_then(Value::as_array).cloned().unwrap_or_default().into_iter().filter_map(|i| {
                let s = i.get("snippet")?;
                let id = s.pointer("/resourceId/videoId").and_then(Value::as_str)?;
                let title = s.get("title").and_then(Value::as_str).unwrap_or("");
                if title == "Private video" || title == "Deleted video" { return None; }
                Some(json!({
                    "url": format!("https://www.youtube.com/watch?v={id}"),
                    "title": title,
                    "artist": s.get("videoOwnerChannelTitle").or(s.get("channelTitle")).and_then(Value::as_str).unwrap_or(""),
                    "art": format!("https://i.ytimg.com/vi/{id}/hqdefault.jpg"),
                    "durationMs": 0
                }))
            }).collect();
            json_status(StatusCode::OK, json!({"kind": "youtube-playlist", "title": "", "tracks": tracks}))
        }
        _ => err(StatusCode::NOT_FOUND, "YouTube did not return that playlist (it may be private)."),
    }
}

pub async fn lyrics(state: &AppState, query: &HashMap<String, String>) -> Response {
    let p = query.get("p").cloned().unwrap_or_default();
    if !Regex::new(r"^(get|search)\?[^#]{1,400}$").unwrap().is_match(&p) {
        return err(StatusCode::BAD_REQUEST, "Bad request.");
    }
    match state.sb.http.get(format!("https://lrclib.net/api/{p}")).header("user-agent", "M-ID lyrics proxy").send().await {
        Ok(r) if r.status().as_u16() == 404 => json_status(StatusCode::NOT_FOUND, json!(null)),
        Ok(r) if r.status().is_success() => json_status(StatusCode::OK, r.json::<Value>().await.unwrap_or(json!(null))),
        _ => err(StatusCode::BAD_GATEWAY, "Couldn't reach LRCLIB."),
    }
}

pub async fn anilist(state: &AppState, query: &HashMap<String, String>) -> Response {
    let q = query.get("q").cloned().unwrap_or_default();
    if q.trim().is_empty() {
        return json_status(StatusCode::OK, json!({"results": []}));
    }
    let body = json!({
        "query": "query ($q: String) { Page(perPage: 8) { media(search: $q, type: ANIME) { id title { romaji english } coverImage { large } seasonYear episodes format genres averageScore description(asHtml: false) } } }",
        "variables": {"q": q}
    });
    match state.sb.http.post("https://graphql.anilist.co").json(&body).send().await {
        Ok(r) if r.status().is_success() => {
            let d: Value = r.json().await.unwrap_or(json!({}));
            let media = d.pointer("/data/Page/media").cloned().unwrap_or(json!([]));
            json_status(StatusCode::OK, json!({"results": media}))
        }
        _ => err(StatusCode::BAD_GATEWAY, "AniList could not be reached."),
    }
}

async fn spotify_token(state: &AppState) -> Option<String> {
    let id = std::env::var("SPOTIFY_CLIENT_ID").ok().filter(|s| !s.is_empty())?;
    let secret = std::env::var("SPOTIFY_CLIENT_SECRET").ok().filter(|s| !s.is_empty())?;
    let now = chrono::Utc::now().timestamp();
    if let Ok(guard) = SPOTIFY.lock() {
        if let Some((tok, exp)) = guard.as_ref() {
            if *exp > now + 30 {
                return Some(tok.clone());
            }
        }
    }
    let basic = base64::Engine::encode(&base64::engine::general_purpose::STANDARD, format!("{id}:{secret}"));
    let r = state.sb.http.post("https://accounts.spotify.com/api/token")
        .header("authorization", format!("Basic {basic}"))
        .header("content-type", "application/x-www-form-urlencoded")
        .body("grant_type=client_credentials")
        .send().await.ok()?;
    if !r.status().is_success() {
        return None;
    }
    let d: Value = r.json().await.ok()?;
    let tok = d.get("access_token").and_then(Value::as_str)?.to_string();
    let exp = now + d.get("expires_in").and_then(Value::as_i64).unwrap_or(3600);
    if let Ok(mut guard) = SPOTIFY.lock() {
        *guard = Some((tok.clone(), exp));
    }
    Some(tok)
}

async fn find_cover(state: &AppState, title: &str, author: &str) -> Option<Value> {
    let term = format!("{author} {title}");
    let url = format!("https://itunes.apple.com/search?media=music&entity=song&limit=5&term={}", enc(term.trim()));
    let r = state.sb.http.get(url).send().await.ok()?;
    let d: Value = r.json().await.ok()?;
    let hit = d.get("results").and_then(Value::as_array)?.iter().find(|x| x.get("artworkUrl100").is_some())?;
    let art = hit.get("artworkUrl100").and_then(Value::as_str).unwrap_or("").replace("100x100bb", "600x600bb");
    Some(json!({
        "art": art,
        "title": hit.get("trackName"),
        "artist": hit.get("artistName"),
        "album": hit.get("collectionName"),
        "durationMs": hit.get("trackTimeMillis").and_then(Value::as_i64).unwrap_or(0)
    }))
}

fn enc(s: &str) -> String {
    url::form_urlencoded::byte_serialize(s.as_bytes()).collect()
}
