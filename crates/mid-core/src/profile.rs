use crate::config::*;
use crate::links::{clean_donate, clean_pay_qr, clean_spotify, clean_youtube_playlist};
use regex::Regex;
use serde::{Deserialize, Serialize};
use serde_json::{json, Map, Value};
use std::sync::OnceLock;

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Profile {
    #[serde(flatten)]
    pub data: Map<String, Value>,
}

impl Profile {
    pub fn slug(&self) -> String {
        self.data.get("slug").and_then(Value::as_str).unwrap_or("").to_string()
    }
    pub fn name(&self) -> String {
        self.data.get("name").and_then(Value::as_str).unwrap_or("Creator").to_string()
    }
    pub fn str(&self, key: &str) -> String {
        match self.data.get(key) {
            Some(Value::String(s)) => s.clone(),
            Some(Value::Number(n)) => n.to_string(),
            Some(Value::Bool(b)) => b.to_string(),
            _ => String::new(),
        }
    }
    pub fn bool(&self, key: &str) -> bool {
        self.data.get(key).and_then(Value::as_bool).unwrap_or(false)
    }
}

fn str_max(v: &Value, max: usize) -> String {
    let s = match v {
        Value::String(s) => s.clone(),
        Value::Null => String::new(),
        other => other.to_string().trim_matches('"').to_string(),
    };
    s.trim().chars().take(max).collect()
}

fn clamp_int(v: &Value, lo: i64, hi: i64, dflt: i64) -> i64 {
    let n = match v {
        Value::Number(n) => n.as_f64().unwrap_or(dflt as f64).round() as i64,
        Value::String(s) => s.parse::<f64>().unwrap_or(dflt as f64).round() as i64,
        _ => dflt,
    };
    n.clamp(lo, hi)
}

fn hex_ok(v: &str) -> bool {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r"^#[0-9a-fA-F]{6}$").unwrap()).is_match(v)
}

fn media_ok(v: &str) -> bool {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(r"(?i)^(https?://\S+|data:image/(?:jpeg|png|webp|gif);base64,[A-Za-z0-9+/=]+)$").unwrap()
    })
    .is_match(v)
}

pub fn default_new() -> Map<String, Value> {
    let mut m = Map::new();
    m.insert("layout".into(), json!("basic"));
    m.insert("name".into(), json!("Creator"));
    m.insert("role".into(), json!(""));
    m.insert("bio".into(), json!(""));
    m.insert("country".into(), json!("Malaysia"));
    m.insert("city".into(), json!(""));
    m.insert("avatar".into(), json!(""));
    m.insert("banner".into(), json!(""));
    m.insert("theme".into(), json!("ice"));
    m.insert("openTime".into(), json!("09:00"));
    m.insert("closeTime".into(), json!("23:00"));
    m.insert("timezone".into(), json!("Asia/Kuala_Lumpur"));
    m.insert("gaming".into(), json!([]));
    m.insert("channels".into(), json!([]));
    m.insert("shopEnabled".into(), json!(false));
    m.insert("products".into(), json!([]));
    m.insert("musicAuto".into(), json!(true));
    m.insert("lyrics".into(), json!(true));
    m.insert("lyricsAuto".into(), json!(true));
    m.insert("musicOn".into(), json!(true));
    m.insert("animeOn".into(), json!(true));
    m.insert("listed".into(), json!(true));
    m.insert("showVisits".into(), json!(true));
    m.insert("showReactions".into(), json!(true));
    m.insert("currency".into(), json!("auto"));
    m
}

pub fn default_maple() -> Map<String, Value> {
    let mut m = default_new();
    m.insert("name".into(), json!("ᴍᴀᴘʟᴇ☆"));
    m.insert("role".into(), json!("Digital Creator"));
    m.insert("bio".into(), json!("Assalamualaikum & hello. Welcome to my digital card — tap a link below to connect, or save my contact in one tap."));
    m.insert("city".into(), json!("Masai, Johor"));
    m.insert("theme".into(), json!("maple"));
    m.insert("layout".into(), json!("star"));
    m.insert("cardTag".into(), json!("ID / 001"));
    m.insert("statusText".into(), json!("Coding Roblox Studio mini-games & Grinding MLBB"));
    m.insert(
        "gaming".into(),
        json!([
            {"platform":"Roblox","value":"https://www.roblox.com/share?code=4adad911d156734abe482fec0cb93fc7&type=Profile&source=ProfileShare&stamp=1792399648738"},
            {"platform":"Mobile Legends","value":"37704847"}
        ]),
    );
    m.insert(
        "channels".into(),
        json!([
            {"platform":"YouTube","value":"https://youtube.com/@w._zii?sub_confirmation=1"},
            {"platform":"WhatsApp","value":"https://wa.me/wzii1?s=t"},
            {"platform":"Instagram","value":"https://www.instagram.com/wziiii._"},
            {"platform":"TikTok","value":"https://www.tiktok.com/@wzii._"},
            {"platform":"Discord","value":"399869638093307904"}
        ]),
    );
    m
}

pub fn unpack_row(row: &Value) -> Profile {
    let slug = row.get("slug").and_then(Value::as_str).unwrap_or("").to_string();
    let mut extra = Map::new();
    let mut name = row.get("name").and_then(Value::as_str).unwrap_or("Creator").to_string();
    if name.starts_with("{\"__dig\":") {
        if let Ok(Value::Object(parsed)) = serde_json::from_str::<Value>(&name) {
            extra = parsed;
            name = extra.get("name").and_then(Value::as_str).unwrap_or("Creator").to_string();
        }
    }
    extra.remove("likes");
    extra.remove("visits");
    extra.remove("reactions");
    extra.remove("__dig");
    let mut base = if slug == "maple" { default_maple() } else { default_new() };
    for (k, v) in extra {
        base.insert(k, v);
    }
    // column fallbacks when the row is not packed
    for key in ["bio", "country", "city", "avatar", "banner", "theme", "gaming", "channels"] {
        if !base.contains_key(key) {
            if let Some(v) = row.get(key) {
                base.insert(key.into(), v.clone());
            }
        }
    }
    let db_no = row.get("card_no").and_then(Value::as_i64).unwrap_or(0);
    let packed_no = base.get("cardNo").and_then(Value::as_i64).unwrap_or(0);
    let card_no = if db_no > 0 {
        db_no
    } else if packed_no > 0 {
        packed_no
    } else if slug == "maple" {
        1
    } else {
        0
    };
    base.insert("name".into(), json!(name));
    base.insert("slug".into(), json!(slug));
    base.insert("cardNo".into(), json!(card_no));
    if let Some(id) = row.get("id") {
        base.insert("id".into(), id.clone());
    }
    if !base.get("gaming").map(Value::is_array).unwrap_or(false) {
        base.insert("gaming".into(), json!([]));
    }
    if !base.get("channels").map(Value::is_array).unwrap_or(false) {
        base.insert("channels".into(), json!([]));
    }
    Profile { data: base }
}

fn clean_rows(v: &Value, max: usize) -> Value {
    let arr = v.as_array().cloned().unwrap_or_default();
    let rows: Vec<Value> = arr
        .into_iter()
        .take(max)
        .filter_map(|x| {
            let platform = str_max(x.get("platform").unwrap_or(&Value::Null), 40);
            let value = str_max(x.get("value").unwrap_or(&Value::Null), 200);
            if platform.is_empty() || value.is_empty() {
                None
            } else {
                Some(json!({"platform": platform, "value": value}))
            }
        })
        .collect();
    json!(rows)
}

fn art_ok(v: &str) -> bool {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(r"(?i)^https://(?:i\.ytimg\.com/vi/[A-Za-z0-9_-]{11}/[a-z0-9]+\.jpg|i\.scdn\.co|image-cdn-[a-z0-9-]+\.spotifycdn\.com|mosaic\.scdn\.co|[a-z0-9-]+\.anilist\.co|s4\.anilist\.co|is\d-ssl\.mzstatic\.com|([a-z0-9-]+\.)?dzcdn\.net|qebbuxixnqsqjuprfpyv\.supabase\.co/storage/v1/object/public/song-media)/\S{1,400}$").unwrap()
    })
    .is_match(v)
}

fn song_ok(v: &str) -> bool {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(r"^https://qebbuxixnqsqjuprfpyv\.supabase\.co/storage/v1/object/public/song-media/[0-9a-f-]{36}/[a-z0-9]{8,24}\.(?:mp3|m4a|aac|ogg|wav|flac|webm)$").unwrap()
    })
    .is_match(v)
}

pub fn clean_profile(m: &mut Map<String, Value>) {
    let layout = m.get("layout").and_then(Value::as_str).unwrap_or("basic");
    m.insert(
        "layout".into(),
        json!(if ["star", "builder", "deck"].contains(&layout) { layout } else { "basic" }),
    );
    if let Some(frame) = m.get("frame").and_then(Value::as_str) {
        m.insert("frame".into(), json!(if FRAMES.contains(&frame) { frame } else { "" }));
    } else {
        m.insert("frame".into(), json!(""));
    }
    let deco = m.get("avatarDeco").and_then(Value::as_str).unwrap_or("");
    m.insert(
        "avatarDeco".into(),
        json!(if ["neon", "holo", "dots", "sparkle", "ears", "halo", "wreath", "glitch"].contains(&deco) {
            deco
        } else {
            ""
        }),
    );
    let deco_c = m.get("avatarDecoColor").and_then(Value::as_str).unwrap_or("");
    m.insert("avatarDecoColor".into(), json!(if hex_ok(deco_c) { deco_c } else { "" }));
    for key in ["accent", "accent2", "payFg", "payBg"] {
        if let Some(v) = m.get(key).and_then(Value::as_str) {
            m.insert(key.into(), json!(if hex_ok(v) { v } else { "" }));
        }
    }
    if let Some(v) = m.get("cardTag") {
        m.insert("cardTag".into(), json!(str_max(v, 24)));
    }
    if let Some(v) = m.get("statusText") {
        m.insert("statusText".into(), json!(str_max(v, 90)));
    }
    if let Some(v) = m.get("footerText") {
        m.insert("footerText".into(), json!(str_max(v, 40)));
    }
    if let Some(v) = m.get("bio") {
        m.insert("bio".into(), json!(str_max(v, 600)));
    }
    if let Some(v) = m.get("role") {
        m.insert("role".into(), json!(str_max(v, 80)));
    }
    if let Some(v) = m.get("name") {
        let name = str_max(v, 80);
        m.insert("name".into(), json!(if name.is_empty() { "Creator".into() } else { name }));
    }
    let status = m.get("statusMode").and_then(Value::as_str).unwrap_or("auto");
    m.insert(
        "statusMode".into(),
        json!(if ["auto", "online", "offline", "hidden"].contains(&status) { status } else { "auto" }),
    );
    let shape = m.get("avatarShape").and_then(Value::as_str).unwrap_or("circle");
    m.insert(
        "avatarShape".into(),
        json!(if ["circle", "rounded", "square"].contains(&shape) { shape } else { "circle" }),
    );
    if let Some(v) = m.get("spotify") {
        m.insert("spotify".into(), json!(clean_spotify(v.as_str().unwrap_or(""))));
    }
    if let Some(v) = m.get("donate") {
        m.insert("donate".into(), json!(clean_donate(v.as_str().unwrap_or(""))));
    }
    if let Some(v) = m.get("donateLabel") {
        m.insert("donateLabel".into(), json!(str_max(v, 24)));
    }
    if let Some(v) = m.get("shopWhatsApp") {
        m.insert("shopWhatsApp".into(), json!(str_max(v, 120)));
    }
    if let Some(v) = m.get("contactPhone") {
        let phone = str_max(v, 30);
        let ok = phone.chars().all(|c| c.is_ascii_digit() || "+-() .".contains(c));
        m.insert("contactPhone".into(), json!(if ok { phone } else { String::new() }));
    }
    if let Some(v) = m.get("contactEmail") {
        let email = str_max(v, 190);
        let ok = Regex::new(r"^[^\s@]{1,64}@[^\s@]{1,120}\.[^\s@]{2,}$").unwrap().is_match(&email);
        m.insert("contactEmail".into(), json!(if ok { email } else { String::new() }));
    }
    if let Some(v) = m.get("shopTitle") {
        m.insert("shopTitle".into(), json!(str_max(v, 24)));
    }
    if let Some(v) = m.get("shopNote") {
        m.insert("shopNote".into(), json!(str_max(v, 120)));
    }
    let currency = m.get("currency").and_then(Value::as_str).unwrap_or("auto");
    m.insert(
        "currency".into(),
        json!(if ["auto", "MYR", "SGD", "IDR", "BND", "PHP", "THB", "USD"].contains(&currency) {
            currency
        } else {
            "auto"
        }),
    );
    if let Some(v) = m.get("payQr") {
        m.insert("payQr".into(), json!(clean_pay_qr(v.as_str().unwrap_or(""))));
    }
    if m.get("payEnabled").and_then(Value::as_bool) == Some(true)
        && m.get("payQr").and_then(Value::as_str).unwrap_or("").is_empty()
    {
        m.insert("payEnabled".into(), json!(false));
    }
    if let Some(v) = m.get("gaming") {
        m.insert("gaming".into(), clean_rows(v, 24));
    }
    if let Some(v) = m.get("channels") {
        m.insert("channels".into(), clean_rows(v, 24));
    }
    let style = m.get("cardStyle").and_then(Value::as_str).unwrap_or("default");
    m.insert(
        "cardStyle".into(),
        json!(if ["default", "outline", "solid", "neon", "bubble", "tinted"].contains(&style) {
            style
        } else {
            "default"
        }),
    );
    if let Some(v) = m.get("glassBlur") {
        m.insert("glassBlur".into(), json!(clamp_int(v, 0, 40, 14)));
    }
    if let Some(v) = m.get("bannerGray") {
        m.insert("bannerGray".into(), json!(clamp_int(v, 0, 100, 75)));
    }
    if let Some(v) = m.get("bannerDim") {
        m.insert("bannerDim".into(), json!(clamp_int(v, 30, 100, 72)));
    }
    for key in BOOLS {
        if let Some(v) = m.get(*key) {
            let b = v.as_bool().unwrap_or(false) || v.as_str() == Some("true");
            m.insert((*key).into(), json!(b));
        }
    }
    if let Some(Value::Array(specs)) = m.get("specs").cloned() {
        let rows: Vec<Value> = specs
            .into_iter()
            .take(12)
            .filter_map(|x| {
                let label = str_max(x.get("label").unwrap_or(&Value::Null), 24);
                let value = str_max(x.get("value").unwrap_or(&Value::Null), 60);
                if label.is_empty() || value.is_empty() {
                    None
                } else {
                    Some(json!({"label": label, "value": value}))
                }
            })
            .collect();
        m.insert("specs".into(), json!(rows));
    }
    if let Some(Value::Array(gear)) = m.get("gear").cloned() {
        let kinds = ["phone", "tablet", "laptop", "pc", "vr", "gpu", "other"];
        let rows: Vec<Value> = gear
            .into_iter()
            .take(12)
            .filter_map(|x| {
                let k = x.get("k").and_then(Value::as_str).unwrap_or("other");
                let n = str_max(x.get("n").unwrap_or(&Value::Null), 60);
                if n.is_empty() {
                    None
                } else {
                    Some(json!({"k": if kinds.contains(&k) { k } else { "other" }, "n": n}))
                }
            })
            .collect();
        m.insert("gear".into(), json!(rows));
    }
    if let Some(song) = m.get("song").cloned() {
        m.insert("song".into(), clean_song(&song));
    }
    if let Some(v) = m.get("musicLikes").cloned() {
        m.insert("musicLikes".into(), clean_music_likes(&v));
    }
    if let Some(v) = m.get("anime").cloned() {
        m.insert("anime".into(), clean_anime(&v));
    }
    if let Some(v) = m.get("products").cloned() {
        m.insert("products".into(), clean_products(&v));
    }
    if let Some(v) = m.get("blocks").cloned() {
        m.insert("blocks".into(), clean_blocks(&v));
    }
    for key in ["musicTitle", "animeTitle"] {
        if let Some(v) = m.get(key) {
            m.insert(key.into(), json!(str_max(v, 40)));
        }
    }
    for key in ["musicSub", "animeSub"] {
        if let Some(v) = m.get(key) {
            m.insert(key.into(), json!(str_max(v, 80)));
        }
    }
    let deck = m.get("deckBg").and_then(Value::as_str).unwrap_or("theme");
    m.insert(
        "deckBg".into(),
        json!(if ["theme", "banner", "custom"].contains(&deck) { deck } else { "theme" }),
    );
    if let Some(v) = m.get("deckDim") {
        m.insert("deckDim".into(), json!(clamp_int(v, 0, 90, 40)));
    }
    if let Some(v) = m.get("deckBlur") {
        m.insert("deckBlur".into(), json!(clamp_int(v, 0, 24, 0)));
    }
    let _ = (art_ok, song_ok, media_ok);
}

fn clean_song(x: &Value) -> Value {
    let audio = x.get("audio").and_then(Value::as_str).unwrap_or("").trim();
    if !song_ok(audio) {
        return Value::Null;
    }
    let art = x.get("art").and_then(Value::as_str).unwrap_or("").trim();
    json!({
        "audio": audio,
        "title": str_max(x.get("title").unwrap_or(&Value::Null), 120).if_empty("Untitled"),
        "artist": str_max(x.get("artist").unwrap_or(&Value::Null), 120),
        "art": if art_ok(art) { art } else { "" },
        "durationMs": clamp_int(x.get("durationMs").unwrap_or(&Value::Null), 0, 3_600_000, 0),
        "note": str_max(x.get("note").unwrap_or(&Value::Null), 140),
    })
}

trait IfEmpty {
    fn if_empty(self, fallback: &str) -> String;
}
impl IfEmpty for String {
    fn if_empty(self, fallback: &str) -> String {
        if self.is_empty() { fallback.to_string() } else { self }
    }
}

fn clean_music_likes(v: &Value) -> Value {
    let mut seen = std::collections::HashSet::new();
    let rows: Vec<Value> = v
        .as_array()
        .cloned()
        .unwrap_or_default()
        .into_iter()
        .take(24)
        .filter_map(|x| {
            if x.get("audio").is_some() {
                let song = clean_song(&x);
                let audio = song.get("audio").and_then(Value::as_str).unwrap_or("").to_string();
                if song.is_null() || !seen.insert(audio) {
                    return None;
                }
                return Some(song);
            }
            let raw = x.get("url").and_then(Value::as_str).unwrap_or("");
            let mut url = clean_spotify(raw);
            if url.is_empty() {
                url = clean_youtube_playlist(raw);
            }
            if url.is_empty() || !seen.insert(url.clone()) {
                return None;
            }
            if !(url.contains("/track/") || url.contains("/album/") || url.contains("/playlist/") || url.contains("/episode/") || url.contains("youtube.com/watch") || url.contains("youtube.com/playlist")) {
                return None;
            }
            let art = x.get("art").and_then(Value::as_str).unwrap_or("");
            Some(json!({
                "url": url,
                "title": str_max(x.get("title").unwrap_or(&Value::Null), 120),
                "artist": str_max(x.get("artist").unwrap_or(&Value::Null), 120),
                "art": if art_ok(art) { art } else { "" },
                "note": str_max(x.get("note").unwrap_or(&Value::Null), 140),
            }))
        })
        .collect();
    json!(rows)
}

fn clean_anime(v: &Value) -> Value {
    let statuses = ["watching", "completed", "hold", "dropped", "plan"];
    let mut seen = std::collections::HashSet::new();
    let rows: Vec<Value> = v
        .as_array()
        .cloned()
        .unwrap_or_default()
        .into_iter()
        .take(48)
        .filter_map(|x| {
            let id = clamp_int(x.get("id").unwrap_or(&Value::Null), 1, 9_999_999, 0);
            if id == 0 || !seen.insert(id) {
                return None;
            }
            let cover = x.get("cover").and_then(Value::as_str).unwrap_or("");
            let status = x.get("status").and_then(Value::as_str).unwrap_or("completed");
            let rating = x.get("rating").and_then(Value::as_f64).unwrap_or(0.0);
            let title = {
                let t = str_max(x.get("title").unwrap_or(&Value::Null), 140);
                if t.is_empty() { "Untitled".to_string() } else { t }
            };
            Some(json!({
                "id": id,
                "title": title,
                "alt": str_max(x.get("alt").unwrap_or(&Value::Null), 140),
                "cover": if art_ok(cover) { cover } else { "" },
                "year": clamp_int(x.get("year").unwrap_or(&Value::Null), 0, 2100, 0),
                "eps": clamp_int(x.get("eps").unwrap_or(&Value::Null), 0, 5000, 0),
                "format": str_max(x.get("format").unwrap_or(&Value::Null), 16),
                "genres": x.get("genres").and_then(Value::as_array).cloned().unwrap_or_default().into_iter().take(4).map(|g| str_max(&g, 24)).filter(|g| !g.is_empty()).collect::<Vec<_>>(),
                "score": clamp_int(x.get("score").unwrap_or(&Value::Null), 0, 100, 0),
                "desc": str_max(x.get("desc").unwrap_or(&Value::Null), 320),
                "status": if statuses.contains(&status) { status } else { "completed" },
                "rating": ((rating * 2.0).round() / 2.0).clamp(0.0, 10.0),
                "note": str_max(x.get("note").unwrap_or(&Value::Null), 140),
                "cats": x.get("cats").cloned().unwrap_or(json!([])),
            }))
        })
        .collect();
    json!(rows)
}

fn clean_products(v: &Value) -> Value {
    let rows: Vec<Value> = v
        .as_array()
        .cloned()
        .unwrap_or_default()
        .into_iter()
        .take(12)
        .filter_map(|x| {
            let name = str_max(x.get("name").unwrap_or(&Value::Null), 60);
            if name.is_empty() {
                return None;
            }
            let mut price = x.get("price").and_then(Value::as_f64).unwrap_or(0.0);
            if !price.is_finite() || price < 0.0 {
                price = 0.0;
            }
            price = (price.min(10_000_000.0) * 100.0).round() / 100.0;
            let image = str_max(x.get("image").unwrap_or(&Value::Null), 130_000);
            Some(json!({
                "name": name,
                "desc": str_max(x.get("desc").unwrap_or(&Value::Null), 160),
                "price": price,
                "image": if media_ok(&image) { image } else { String::new() },
                "soldOut": x.get("soldOut").and_then(Value::as_bool).unwrap_or(false),
            }))
        })
        .collect();
    json!(rows)
}

fn clean_blocks(v: &Value) -> Value {
    let types = ["text", "img", "btn", "shape", "emoji", "avatar", "ask"];
    let rows: Vec<Value> = v
        .as_array()
        .cloned()
        .unwrap_or_default()
        .into_iter()
        .take(80)
        .filter(|x| types.contains(&x.get("t").and_then(Value::as_str).unwrap_or("")))
        .map(|x| {
            json!({
                "id": str_max(x.get("id").unwrap_or(&Value::Null), 16),
                "t": x.get("t").cloned().unwrap_or(json!("text")),
                "x": clamp_int(x.get("x").unwrap_or(&Value::Null), -200, 600, 20),
                "y": clamp_int(x.get("y").unwrap_or(&Value::Null), -100, 3000, 20),
                "w": clamp_int(x.get("w").unwrap_or(&Value::Null), 10, 600, 120),
                "h": clamp_int(x.get("h").unwrap_or(&Value::Null), 10, 3000, 40),
                "r": clamp_int(x.get("r").unwrap_or(&Value::Null), -180, 180, 0),
                "o": x.get("o").and_then(Value::as_f64).unwrap_or(1.0).clamp(0.0, 1.0),
                "txt": str_max(x.get("txt").unwrap_or(&Value::Null), 600),
                "src": x.get("src").and_then(Value::as_str).unwrap_or(""),
                "url": x.get("url").and_then(Value::as_str).unwrap_or(""),
                "fs": clamp_int(x.get("fs").unwrap_or(&Value::Null), 6, 120, 18),
                "c": x.get("c").and_then(Value::as_str).filter(|c| hex_ok(c)).unwrap_or("#b3122e"),
                "bg": x.get("bg").and_then(Value::as_str).filter(|c| hex_ok(c)).unwrap_or("#e11d48"),
            })
        })
        .collect();
    json!(rows)
}

pub fn pack_profile(slug: &str, data: &Map<String, Value>) -> String {
    let mut stored = data.clone();
    stored.remove("id");
    stored.remove("likes");
    stored.remove("visits");
    stored.remove("reactions");
    stored.remove("badges");
    stored.insert("__dig".into(), json!(1));
    stored.insert("slug".into(), json!(slug));
    serde_json::to_string(&Value::Object(stored)).unwrap_or_else(|_| "{}".into())
}
