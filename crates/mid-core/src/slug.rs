use crate::config::RESERVED_SLUGS;
use regex::Regex;
use std::sync::OnceLock;

fn slug_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r"^[a-z0-9](?:[a-z0-9-]{1,28}[a-z0-9])$").unwrap())
}

pub fn norm_slug(value: &str) -> String {
    value.trim().to_lowercase()
}

pub fn slug_problem(slug: &str, is_owner: bool) -> Option<String> {
    if slug.is_empty() {
        return Some("Choose a link first.".into());
    }
    if slug == "maple" {
        return if is_owner {
            None
        } else {
            Some("Reserved for site owner.".into())
        };
    }
    if !slug_re().is_match(slug) || slug.contains("--") {
        return Some("Use a–z, 0–9 and single dashes only (3–30 characters).".into());
    }
    if RESERVED_SLUGS.contains(&slug) {
        return Some("That link is reserved. Choose another.".into());
    }
    None
}
