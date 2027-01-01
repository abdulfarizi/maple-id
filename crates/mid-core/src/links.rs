use regex::Regex;
use std::sync::OnceLock;
use url::Url;

fn yt_id_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r"^[A-Za-z0-9_-]{11}$").unwrap())
}

pub fn clean_youtube(raw: &str) -> String {
    let v = raw.trim();
    if yt_id_re().is_match(v) {
        return format!("https://www.youtube.com/watch?v={v}");
    }
    let candidate = if v.starts_with("http://") || v.starts_with("https://") {
        v.to_string()
    } else {
        format!("https://{v}")
    };
    let Ok(u) = Url::parse(&candidate) else {
        return String::new();
    };
    let host = u.host_str().unwrap_or("").trim_start_matches("www.").trim_start_matches("m.").trim_start_matches("music.");
    let mut id = String::new();
    if host == "youtu.be" {
        id = u.path().trim_start_matches('/').chars().take(11).collect();
    } else if host == "youtube.com" || host == "youtube-nocookie.com" {
        if let Some((_, value)) = u.query_pairs().find(|(k, _)| k == "v") {
            id = value.chars().take(11).collect();
        } else if let Some(caps) = Regex::new(r"^/(?:embed|shorts|live|v)/([A-Za-z0-9_-]{11})")
            .ok()
            .and_then(|re| re.captures(u.path()))
        {
            id = caps[1].to_string();
        }
    }
    if yt_id_re().is_match(&id) {
        format!("https://www.youtube.com/watch?v={id}")
    } else {
        String::new()
    }
}

pub fn youtube_id(raw: &str) -> String {
    clean_youtube(raw)
        .rsplit('=')
        .next()
        .unwrap_or("")
        .to_string()
}

pub fn clean_youtube_playlist(raw: &str) -> String {
    let v = raw.trim();
    let candidate = if v.starts_with("http://") || v.starts_with("https://") {
        v.to_string()
    } else {
        format!("https://{v}")
    };
    let Ok(u) = Url::parse(&candidate) else {
        return String::new();
    };
    let host = u.host_str().unwrap_or("").trim_start_matches("www.").trim_start_matches("m.").trim_start_matches("music.");
    if host != "youtube.com" && host != "youtube-nocookie.com" && host != "youtu.be" {
        return String::new();
    }
    let list = u.query_pairs().find(|(k, _)| k == "list").map(|(_, v)| v.into_owned()).unwrap_or_default();
    if list.is_empty() || !list.chars().all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-') {
        return String::new();
    }
    format!("https://www.youtube.com/playlist?list={list}")
}

pub fn clean_spotify(raw: &str) -> String {
    let v = raw.trim();
    let re = Regex::new(r"(?i)^(?:spotify:(playlist|album|track|artist|show|episode):([A-Za-z0-9]{22})|https?://open\.spotify\.com/(?:intl-[a-z]{2,5}/)?(?:embed/)?(playlist|album|track|artist|show|episode)/([A-Za-z0-9]{22}))").unwrap();
    if let Some(c) = re.captures(v) {
        let kind = c.get(1).or_else(|| c.get(3)).map(|m| m.as_str().to_lowercase()).unwrap_or_default();
        let id = c.get(2).or_else(|| c.get(4)).map(|m| m.as_str()).unwrap_or("");
        if !kind.is_empty() && id.len() == 22 {
            return format!("https://open.spotify.com/{kind}/{id}");
        }
    }
    clean_youtube(v)
}

pub fn clean_donate(raw: &str) -> String {
    let v = raw.trim().trim_start_matches('@');
    if v.is_empty() {
        return String::new();
    }
    if Regex::new(r"^[A-Za-z0-9_.-]{1,60}$").unwrap().is_match(v) {
        return format!("https://sociabuzz.com/{v}/donate");
    }
    let candidate = if v.starts_with("http://") || v.starts_with("https://") {
        v.to_string()
    } else {
        format!("https://{v}")
    };
    match Url::parse(&candidate) {
        Ok(u) if (u.scheme() == "http" || u.scheme() == "https") && u.host_str().unwrap_or("").contains('.') => {
            u.as_str().chars().take(300).collect()
        }
        _ => String::new(),
    }
}

pub fn crc16_hex(input: &str) -> String {
    let mut crc: u16 = 0xFFFF;
    for b in input.bytes() {
        crc ^= (b as u16) << 8;
        for _ in 0..8 {
            crc = if crc & 0x8000 != 0 {
                (crc << 1) ^ 0x1021
            } else {
                crc << 1
            };
        }
    }
    format!("{crc:04X}")
}

pub fn clean_pay_qr(raw: &str) -> String {
    let v = raw.trim();
    if v.len() < 30 || v.len() > 600 || !v.bytes().all(|b| (0x20..=0x7e).contains(&b)) {
        return String::new();
    }
    if !(v.starts_with("000201") || v.starts_with("000202")) {
        return String::new();
    }
    let bytes = v.as_bytes();
    let mut i = 0;
    let mut last = "";
    while i < bytes.len() {
        if i + 4 > bytes.len() {
            return String::new();
        }
        let id = &v[i..i + 2];
        let ln = &v[i + 2..i + 4];
        if !id.chars().all(|c| c.is_ascii_digit()) || !ln.chars().all(|c| c.is_ascii_digit()) {
            return String::new();
        }
        let n: usize = ln.parse().unwrap_or(999);
        if i + 4 + n > v.len() {
            return String::new();
        }
        last = id;
        if id == "63" && (n != 4 || i + 4 + n != v.len()) {
            return String::new();
        }
        i += 4 + n;
    }
    if last == "63" && crc16_hex(&v[..v.len() - 4]) == v[v.len() - 4..].to_uppercase() {
        v.to_string()
    } else {
        String::new()
    }
}
