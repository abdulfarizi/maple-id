use crate::api::{num, text, Api};
use crate::store::{load_mode, load_session, save_mode, save_session, Session};
use dioxus::prelude::*;
use serde_json::{json, Value};

const CSS: &str = include_str!("../assets/main.css");

#[derive(Clone, Routable, Debug, PartialEq)]
enum Route {
    #[layout(Shell)]
    #[route("/")]
    Home {},
    #[route("/explore")]
    Explore {},
    #[route("/feed")]
    Feed {},
    #[route("/login")]
    Login {},
    #[route("/studio")]
    Studio {},
    #[route("/messages")]
    Messages {},
    #[route("/messages/:slug")]
    Thread { slug: String },
    #[route("/alerts")]
    Alerts {},
    #[route("/inbox")]
    Inbox {},
    #[route("/reports")]
    Reports {},
    #[route("/sell")]
    Market {},
    #[route("/sell/manage")]
    Manage {},
    #[route("/sell/:id")]
    Item { id: String },
    #[route("/builder")]
    Builder {},
    #[route("/spotify-callback")]
    Spotify {},
    #[route("/settings")]
    Settings {},
    #[route("/:slug")]
    Profile { slug: String },
}

#[derive(Clone, Copy)]
struct Ctx {
    api: Signal<Api>,
    session: Signal<Option<Session>>,
    me: Signal<Option<Value>>,
    mode: Signal<String>,
    toast: Signal<String>,
    now: Signal<Option<Value>>,
    menu: Signal<bool>,
    compose: Signal<bool>,
    feed_tick: Signal<u32>,
}

#[component]
pub fn App() -> Element {
    let api = use_signal(Api::new);
    let session = use_signal(load_session);
    let mut me = use_signal(|| None::<Value>);
    let mode = use_signal(load_mode);
    let toast = use_signal(String::new);
    let now = use_signal(|| None::<Value>);
    let menu = use_signal(|| false);
    let compose = use_signal(|| false);
    let feed_tick = use_signal(|| 0u32);
    use_context_provider(|| Ctx { api, session, me, mode, toast, now, menu, compose, feed_tick });

    use_effect(move || {
        let api = api();
        let session = session();
        spawn(async move {
            if let Some(s) = session {
                if let Ok(v) = api.get("/api/me", Some(&s)).await {
                    *me.write() = v.get("profile").cloned().filter(|p| !p.is_null());
                }
            }
        });
    });

    rsx! {
        style { "{CSS}" }
        document::Link { rel: "icon", href: "/favicon.png" }
        document::Link { rel: "apple-touch-icon", href: "/apple-icon.png" }
        document::Link { rel: "preconnect", href: "https://fonts.googleapis.com" }
        document::Link { rel: "stylesheet", href: "https://fonts.googleapis.com/css2?family=Fraunces:opsz,wght@9..144,560;9..144,700&family=Outfit:wght@400;500;700&display=swap" }
        Router::<Route> {}
    }
}

#[component]
fn Shell() -> Element {
    let mut ctx = use_context::<Ctx>();
    let route = use_route::<Route>();
    let mode = (ctx.mode)();
    let toast = (ctx.toast)();
    let signed = (ctx.session)().is_some();
    let menu_open = (ctx.menu)();
    let nav = use_navigator();
    rsx! {
        div { class: "app", "data-mode": "{mode}",
            header { class: "topbar",
                button { class: "iconbtn", aria_label: "Open menu", onclick: move |_| ctx.menu.set(true),
                    svg { view_box: "0 0 24 24", fill: "none",
                        path { d: "M4 7h16M4 12h16M4 17h10", stroke: "currentColor", stroke_width: "2.2", stroke_linecap: "round" }
                    }
                }
                Link { to: Route::Home {}, class: "brand",
                    img { class: "emblem", src: "/maple-mid-emblem.png", alt: "" }
                    img { class: "word", src: "/maple-mid-wordmark.png", alt: "M-ID" }
                }
                div { class: "tb-end",
                    if signed {
                        button { class: "iconbtn", aria_label: "Private messages", onclick: move |_| { nav.push(Route::Messages {}); },
                            svg { view_box: "0 0 24 24", fill: "none",
                                rect { x: "3", y: "5.5", width: "18", height: "13", rx: "3", stroke: "currentColor", stroke_width: "2" }
                                path { d: "M4.5 8 12 13.2 19.5 8", stroke: "currentColor", stroke_width: "2", stroke_linecap: "round" }
                            }
                        }
                        Link { to: Route::Studio {}, class: "studio-pill", "Studio" }
                    } else {
                        Link { to: Route::Login {}, class: "studio-pill", "Log in" }
                    }
                    button { class: "iconbtn", aria_label: if mode == "light" { "Dark mode" } else { "Light mode" }, onclick: move |_| {
                        let next = if (ctx.mode)() == "light" { "dark" } else { "light" };
                        save_mode(next);
                        ctx.mode.set(next.to_string());
                    }, if mode == "light" { "☾" } else { "☀" } }
                }
            }
            div { class: if menu_open { "scrim open" } else { "scrim" }, onclick: move |_| ctx.menu.set(false) }
            aside { class: if menu_open { "drawer open" } else { "drawer" },
                div { class: "row", style: "justify-content:space-between;margin-bottom:8px",
                    strong { "M-ID" }
                    button { class: "iconbtn", aria_label: "Close menu", onclick: move |_| ctx.menu.set(false), "✕" }
                }
                Link { to: Route::Home {}, class: if matches!(route, Route::Home {} | Route::Feed {}) { "on" } else { "" }, onclick: move |_| ctx.menu.set(false), if signed { "Feed" } else { "Home" } }
                Link { to: Route::Explore {}, class: if matches!(route, Route::Explore {}) { "on" } else { "" }, onclick: move |_| ctx.menu.set(false), "Explore" }
                Link { to: Route::Market {}, onclick: move |_| ctx.menu.set(false), "Marketplace" }
                if signed {
                    if let Some(slug) = (ctx.me)().and_then(|p| p.get("slug").and_then(Value::as_str).map(|s| s.to_string())) {
                        Link { to: Route::Profile { slug }, onclick: move |_| ctx.menu.set(false), "My card" }
                    }
                    Link { to: Route::Studio {}, onclick: move |_| ctx.menu.set(false), "Studio" }
                    Link { to: Route::Alerts {}, onclick: move |_| ctx.menu.set(false), "Alerts" }
                    Link { to: Route::Messages {}, onclick: move |_| ctx.menu.set(false), "Messages" }
                    button { class: "menu", onclick: move |_| {
                        let api = (ctx.api)();
                        let s = (ctx.session)();
                        spawn(async move { let _ = api.post("/api/auth/logout", s.as_ref(), json!({})).await; });
                        save_session(None);
                        ctx.session.set(None);
                        ctx.me.set(None);
                        ctx.menu.set(false);
                    }, "Log out" }
                } else {
                    Link { to: Route::Login {}, onclick: move |_| ctx.menu.set(false), "Log in" }
                }
                Link { to: Route::Settings {}, onclick: move |_| ctx.menu.set(false), "Settings" }
            }
            main { class: "stage", Outlet::<Route> {} }
            nav { class: "dock",
                Link { to: Route::Home {}, class: if matches!(route, Route::Home {} | Route::Feed {}) { "active" } else { "" }, "Home" }
                Link { to: Route::Explore {}, class: if matches!(route, Route::Explore {}) { "active" } else { "" }, "Explore" }
                button { class: "dock-post", aria_label: "Create a post", onclick: move |_| {
                    if (ctx.session)().is_some() { ctx.compose.set(true); }
                    else { nav.push(Route::Login {}); }
                }, "+" }
                Link { to: Route::Market {}, class: if matches!(route, Route::Market {}) { "active" } else { "" }, "Market" }
                Link { to: Route::Studio {}, class: if matches!(route, Route::Studio {}) { "active" } else { "" }, "You" }
            }
            if (ctx.compose)() {
                ComposeSheet {}
            }
            if let Some(track) = (ctx.now)() {
                Player { track }
            }
            if !toast.is_empty() {
                div { class: "toast", "{toast}" }
            }
        }
    }
}

#[component]
fn ComposeSheet() -> Element {
    let mut ctx = use_context::<Ctx>();
    let mut title = use_signal(String::new);
    let mut body = use_signal(String::new);
    let mut cat = use_signal(|| "general".to_string());
    let mut note = use_signal(String::new);
    let nav = use_navigator();
    rsx! {
        div { class: "sheet", onclick: move |_| ctx.compose.set(false),
            div { class: "sheet-card", onclick: move |e| e.stop_propagation(),
                h2 { "New post" }
                input { placeholder: "Title", value: "{title}", oninput: move |e| title.set(e.value()) }
                textarea { placeholder: "What are you sharing?", value: "{body}", oninput: move |e| body.set(e.value()) }
                select { value: "{cat}", onchange: move |e| cat.set(e.value()),
                    option { value: "general", "General" }
                    option { value: "gaming", "Gaming" }
                    option { value: "showcase", "Showcase" }
                    option { value: "help", "Help" }
                }
                p { class: "err", "{note}" }
                div { class: "row",
                    button { class: "btn ghost", onclick: move |_| ctx.compose.set(false), "Cancel" }
                    button { class: "btn", onclick: move |_| {
                        let api = (ctx.api)();
                        let s = (ctx.session)();
                        let payload = json!({"title": title(), "body": body(), "category": cat()});
                        spawn(async move {
                            match api.post("/api/forum/posts", s.as_ref(), payload).await {
                                Ok(_) => {
                                    ctx.compose.set(false);
                                    ctx.feed_tick.set((ctx.feed_tick)() + 1);
                                    nav.push(Route::Home {});
                                }
                                Err(e) => note.set(e.message),
                            }
                        });
                    }, "Post" }
                }
            }
        }
    }
}

#[component]
fn NavItem(to: Route, label: String, active: bool) -> Element {
    rsx! { Link { to, class: if active { "active" } else { "" }, "{label}" } }
}

fn flash(mut toast: Signal<String>, msg: impl Into<String>) {
    toast.set(msg.into());
}

#[component]
fn Home() -> Element {
    let ctx = use_context::<Ctx>();
    let mut slug = use_signal(String::new);
    let mut status = use_signal(String::new);
    let logged = (ctx.session)().is_some();
    rsx! {
        if logged {
            Feed {}
        } else {
            section { class: "hero",
                div {
                    p { class: "chip", "M-ID · Digital card" }
                    h1 { "One link for every game ID, stream, and social." }
                    p { class: "lede", "Claim a short link, publish your card, and share music, anime, shops, and messages from one modern page." }
                    div { class: "row", style: "margin-top:18px",
                        input { placeholder: "your-name", value: "{slug}", oninput: move |e| slug.set(e.value()) }
                        button { class: "btn", onclick: move |_| {
                            let api = (ctx.api)();
                            let value = slug();
                            spawn(async move {
                                match api.get(&format!("/api/slugs/{value}"), None).await {
                                    Ok(v) if v.get("available").and_then(Value::as_bool) == Some(true) => status.set("Available".into()),
                                    Ok(v) => status.set(text(&v, "reason")),
                                    Err(e) => status.set(e.message),
                                }
                            });
                        }, "Check link" }
                    }
                    p { class: "muted", "{status}" }
                    div { class: "row",
                        Link { to: Route::Login {}, class: "btn", "Create your card" }
                        Link { to: Route::Explore {}, class: "btn ghost", "Explore cards" }
                    }
                }
                div { class: "panel",
                    h2 { "What you get" }
                    p { class: "lede", "Profiles, Studio, Feed, private messages, anonymous notes, music with lyrics, anime lists, QR pay, and the digital marketplace — the same features on the website and the Android app." }
                }
            }
        }
    }
}

#[component]
fn Login() -> Element {
    let mut ctx = use_context::<Ctx>();
    let mut mode = use_signal(|| "login".to_string());
    let mut email = use_signal(String::new);
    let mut password = use_signal(String::new);
    let mut name = use_signal(String::new);
    let mut slug = use_signal(String::new);
    let mut msg = use_signal(String::new);
    let nav = use_navigator();
    rsx! {
        div { class: "panel auth-card",
            p { class: "chip", "M-ID" }
            h1 { if mode() == "signup" { "Create your card" } else if mode() == "forgot" { "Reset password" } else { "Welcome back" } }
            p { class: "lede", if mode() == "signup" { "Pick a link, then fill the card in Studio." } else if mode() == "forgot" { "We will email a reset link if that account exists." } else { "Log in to open Studio, the feed, and messages." } }
            div { class: "tabs",
                button { class: if mode()=="login" {"chip on"} else {"chip"}, onclick: move |_| mode.set("login".into()), "Log in" }
                button { class: if mode()=="signup" {"chip on"} else {"chip"}, onclick: move |_| mode.set("signup".into()), "Sign up" }
                button { class: if mode()=="forgot" {"chip on"} else {"chip"}, onclick: move |_| mode.set("forgot".into()), "Forgot" }
            }
            if mode() == "signup" {
                label { class: "field", span { "Name" } input { value: "{name}", oninput: move |e| name.set(e.value()) } }
                label { class: "field", span { "Link" } input { value: "{slug}", oninput: move |e| slug.set(e.value()) } }
            }
            label { class: "field", span { "Email" } input { placeholder: "you@example.com", value: "{email}", oninput: move |e| email.set(e.value()) } }
            if mode() != "forgot" {
                label { class: "field", span { "Password" } input { r#type: "password", placeholder: "Password", value: "{password}", oninput: move |e| password.set(e.value()) } }
            }
            p { class: "err", "{msg}" }
            button { class: "btn wide", onclick: move |_| {
                let api = (ctx.api)();
                let current = mode();
                let body = json!({"email": email(), "password": password(), "name": name(), "slug": slug()});
                spawn(async move {
                    let path = if current == "signup" { "/api/auth/signup" } else if current == "forgot" { "/api/auth/recover" } else { "/api/auth/login" };
                    match api.post(path, None, body).await {
                        Ok(v) if current == "forgot" => msg.set("If that email exists, a reset link is on the way.".into()),
                        Ok(v) => {
                            let token = text(&v, "access_token");
                            if token.is_empty() {
                                msg.set("Check your email to confirm the account, then log in.".into());
                            } else {
                                let session = Session { access_token: token, refresh_token: text(&v, "refresh_token"), email: email() };
                                save_session(Some(&session));
                                ctx.session.set(Some(session.clone()));
                                if let Ok(me) = api.get("/api/me", Some(&session)).await {
                                    ctx.me.set(me.get("profile").cloned().filter(|p| !p.is_null()));
                                }
                                nav.push(Route::Studio {});
                            }
                        }
                        Err(e) => msg.set(e.message),
                    }
                });
            }, "Continue" }
            button { class: "btn ghost wide", style: "margin-top:10px", onclick: move |_| {
                let api = (ctx.api)();
                spawn(async move {
                    if let Ok(v) = api.get("/api/auth/google", None).await {
                        let url = text(&v, "url");
                        #[cfg(target_arch = "wasm32")]
                        if let Some(w) = web_sys::window() { let _ = w.location().set_href(&url); }
                        #[cfg(not(target_arch = "wasm32"))]
                        msg.set(format!("Open this link to continue with Google: {url}"));
                    }
                });
            }, "Continue with Google" }
        }
    }
}

#[component]
fn Explore() -> Element {
    let ctx = use_context::<Ctx>();
    let mut q = use_signal(String::new);
    let mut sort = use_signal(|| "visits".to_string());
    let mut cards = use_signal(Vec::<Value>::new);
    let mut note = use_signal(|| "Loading…".to_string());
    let load = move || {
        let api = (ctx.api)();
        let query = q();
        let sort = sort();
        spawn(async move {
            match api.get(&format!("/api/directory/stats?sort={sort}&limit=24&q={query}"), None).await {
                Ok(v) => {
                    let slugs = v.get("rows").and_then(Value::as_array).cloned().unwrap_or_default().iter().filter_map(|r| r.get("slug").and_then(Value::as_str)).collect::<Vec<_>>().join(",");
                    let details = api.get(&format!("/api/directory/cards?slugs={slugs}"), None).await.unwrap_or(json!({}));
                    let map = details.get("cards").cloned().unwrap_or(json!({}));
                    let mut out = Vec::new();
                    for row in v.get("rows").and_then(Value::as_array).cloned().unwrap_or_default() {
                        let slug = text(&row, "slug");
                        let mut card = map.get(&slug).cloned().unwrap_or(json!({"slug": slug, "name": slug}));
                        card["visits"] = row.get("visits").cloned().unwrap_or(json!(0));
                        card["likes"] = row.get("likes").cloned().unwrap_or(json!(0));
                        out.push(card);
                    }
                    cards.set(out);
                    note.set(String::new());
                }
                Err(e) => note.set(e.message),
            }
        });
    };
    use_effect(move || load());
    rsx! {
        h1 { "Explore" }
        p { class: "lede", "Find creators by name or link, sorted by visits or likes." }
        div { class: "row",
            input { placeholder: "Search", value: "{q}", oninput: move |e| q.set(e.value()) }
            button { class: "btn", onclick: move |_| load(), "Search" }
            button { class: "btn ghost", onclick: move |_| { sort.set(if sort()=="visits" {"likes".into()} else {"visits".into()}); load(); }, "Sort: {sort}" }
        }
        p { class: "muted", "{note}" }
        if cards().is_empty() && note().is_empty() {
            p { class: "muted", "No cards match that search." }
        }
        div { class: "grid", style: "margin-top:16px",
            for card in cards() {
                Link { to: Route::Profile { slug: text(&card, "slug") }, class: "card panel",
                    h3 { "{text(&card, \"name\")}" }
                    p { class: "muted", "{text(&card, \"role\")} · {text(&card, \"city\")}" }
                    p { class: "stats", "{num(&card, \"visits\")} visits · {num(&card, \"likes\")} likes" }
                }
            }
        }
    }
}

#[component]
fn Feed() -> Element {
    let mut ctx = use_context::<Ctx>();
    let mut posts = use_signal(Vec::<Value>::new);
    let mut title = use_signal(String::new);
    let mut body = use_signal(String::new);
    let mut cat = use_signal(|| "general".to_string());
    let mut note = use_signal(String::new);
    let reload = move || {
        let api = (ctx.api)();
        let session = (ctx.session)();
        spawn(async move {
            let Some(s) = session else { note.set("Log in to read the feed.".into()); return; };
            match api.get("/api/forum/posts", Some(&s)).await {
                Ok(v) => {
                    let mut all = v.get("pinned").and_then(Value::as_array).cloned().unwrap_or_default();
                    all.extend(v.get("posts").and_then(Value::as_array).cloned().unwrap_or_default());
                    posts.set(all);
                    note.set(String::new());
                }
                Err(e) => note.set(e.message),
            }
        });
    };
    let tick = (ctx.feed_tick)();
    use_effect(move || {
        let _ = tick;
        reload();
    });
    rsx! {
        h1 { "Feed" }
        if (ctx.session)().is_none() {
            p { class: "lede", "Log in to post, comment, and message members." }
            Link { to: Route::Login {}, class: "btn", "Log in" }
        } else {
            p { class: "lede", "Tap + to write a post." }
        }
        p { class: "err", "{note}" }
        for post in posts() {
            article { class: "card post",
                div { class: "row",
                    Link { to: Route::Profile { slug: text(&post, "slug") }, "{text(&post, \"name\")}" }
                    span { class: "chip", "{text(&post, \"cat\")}" }
                    if post.get("pinned").and_then(Value::as_bool) == Some(true) { span { class: "chip on", "Pinned" } }
                }
                h3 { "{text(&post, \"title\")}" }
                p { "{text(&post, \"body\")}" }
                div { class: "row",
                    button { class: "btn ghost", onclick: {
                        let id = text(&post, "id");
                        let liked = post.get("liked").and_then(Value::as_bool).unwrap_or(false);
                        move |_| {
                            let api = (ctx.api)();
                            let s = (ctx.session)();
                            let id = id.clone();
                            spawn(async move {
                                let path = format!("/api/forum/posts/{id}/like");
                                let _ = if liked { api.delete(&path, s.as_ref()).await } else { api.post(&path, s.as_ref(), json!({})).await };
                                reload();
                            });
                        }
                    }, if post.get("liked").and_then(Value::as_bool)==Some(true) { "Liked" } else { "Like" } " · {num(&post, \"likes\")}" }
                    span { class: "muted", "{num(&post, \"comments\")} comments" }
                    Link { to: Route::Messages {}, class: "chip", "Message" }
                }
                CommentBox { post_id: text(&post, "id") }
            }
        }
    }
}

#[component]
fn CommentBox(post_id: String) -> Element {
    let ctx = use_context::<Ctx>();
    let mut open = use_signal(|| false);
    let mut comments = use_signal(Vec::<Value>::new);
    let mut draft = use_signal(String::new);
    let post_for_open = post_id.clone();
    rsx! {
        button { class: "btn ghost", onclick: move |_| {
            open.set(!open());
            if !open() { return; }
            let api = (ctx.api)();
            let s = (ctx.session)();
            let id = post_for_open.clone();
            spawn(async move {
                if let Ok(v) = api.get(&format!("/api/forum/posts/{id}/comments"), s.as_ref()).await {
                    comments.set(v.get("comments").and_then(Value::as_array).cloned().unwrap_or_default());
                }
            });
        }, if open() { "Hide comments" } else { "Comments" } }
        if open() {
            for c in comments() {
                p { strong { "{text(&c, \"name\")}" } " {text(&c, \"body\")}" }
            }
            div { class: "row",
                input { value: "{draft}", oninput: move |e| draft.set(e.value()), placeholder: "Write a comment" }
                button { class: "btn", onclick: move |_| {
                    let api = (ctx.api)();
                    let s = (ctx.session)();
                    let id = post_id.clone();
                    let body = draft();
                    spawn(async move {
                        let _ = api.post(&format!("/api/forum/posts/{id}/comments"), s.as_ref(), json!({"body": body})).await;
                        draft.set(String::new());
                    });
                }, "Send" }
            }
        }
    }
}

#[component]
fn Profile(slug: String) -> Element {
    let mut ctx = use_context::<Ctx>();
    let mut profile = use_signal(|| None::<Value>);
    let mut note = use_signal(|| "Loading card…".to_string());
    let mut ask = use_signal(String::new);
    use_effect({
        let slug = slug.clone();
        move || {
            let api = (ctx.api)();
            let slug = slug.clone();
            spawn(async move {
                match api.get(&format!("/api/profiles/{slug}"), None).await {
                    Ok(v) => {
                        profile.set(Some(v));
                        note.set(String::new());
                    }
                    Err(e) => note.set(e.message),
                }
            });
        }
    });
    rsx! {
        p { class: "muted", "{note}" }
        if let Some(p) = profile() {
            article { class: "profile",
                div { class: "banner", style: if text(&p, "banner").is_empty() { String::new() } else { format!("background-image:url({})", text(&p, "banner")) } }
                div { class: "panel", style: "margin-top:-36px",
                    div { class: "row",
                        if text(&p, "avatar").is_empty() { div { class: "avatar" } } else { img { class: "avatar", src: "{text(&p, \"avatar\")}" } }
                        div {
                            h1 { "{text(&p, \"name\")}"
                                if p.pointer("/badges/verified").and_then(Value::as_bool)==Some(true) { span { class: "badge", "✓" } }
                                if p.pointer("/badges/crown").and_then(Value::as_bool)==Some(true) { span { class: "badge", "♛" } }
                            }
                            p { class: "muted", "{text(&p, \"role\")} · {text(&p, \"city\")} {text(&p, \"country\")}" }
                            p { class: "chip", "{text(&p, \"cardTag\")} · ID / {num(&p, \"cardNo\"):03}" }
                        }
                    }
                    p { "{text(&p, \"bio\")}" }
                    if !text(&p, "statusText").is_empty() { p { class: "chip on", "{text(&p, \"statusText\")}" } }
                    p { class: "stats", "{num(&p, \"visits\")} visits · {num(&p, \"likes\")} likes" }
                    div { class: "row",
                        button { class: "btn", onclick: {
                            let slug = slug.clone();
                            move |_| {
                                let api = (ctx.api)();
                                let slug = slug.clone();
                                spawn(async move {
                                    match api.post(&format!("/api/profiles/{slug}/like"), None, json!({})).await {
                                        Ok(_) => flash(ctx.toast, "Thanks for the love"),
                                        Err(e) => flash(ctx.toast, e.message),
                                    }
                                });
                            }
                        }, "Like" }
                        for reaction in ["🔥", "💜", "😂", "👏"] {
                            button { class: "chip", onclick: {
                                let slug = slug.clone();
                                let reaction = reaction.to_string();
                                move |_| {
                                    let api = (ctx.api)();
                                    let slug = slug.clone();
                                    let reaction = reaction.clone();
                                    spawn(async move { let _ = api.post(&format!("/api/profiles/{slug}/react"), None, json!({"reaction": reaction})).await; });
                                }
                            }, "{reaction}" }
                        }
                        Link { to: Route::Thread { slug: slug.clone() }, class: "btn ghost", "Message" }
                        button { class: "btn ghost", onclick: {
                            let p = p.clone();
                            move |_| {
                                if let Some(song) = p.get("song").cloned().filter(|s| !s.is_null()) {
                                    ctx.now.set(Some(song));
                                } else if let Some(first) = p.get("musicLikes").and_then(Value::as_array).and_then(|a| a.first()).cloned() {
                                    ctx.now.set(Some(first));
                                } else if let Some(url) = p.get("spotify").and_then(Value::as_str).filter(|s| !s.is_empty()) {
                                    ctx.now.set(Some(json!({"title": "Featured track", "url": url})));
                                } else {
                                    flash(ctx.toast, "No song on this card");
                                }
                            }
                        }, "Play" }
                    }
                    if (ctx.me)().and_then(|me| me.get("slug").and_then(Value::as_str).map(|s| s == slug)).unwrap_or(false) {
                        Link { to: Route::Studio {}, class: "owner-bar", "✎  This is your card — edit in Studio" }
                    }
                }
                LinkSection { title: "Games", rows: p.get("gaming").cloned().unwrap_or(json!([])) }
                LinkSection { title: "Socials & channels", rows: p.get("channels").cloned().unwrap_or(json!([])) }
                Collection { title: if text(&p,"musicTitle").is_empty() {"Music I like".into()} else { text(&p,"musicTitle") }, items: p.get("musicLikes").cloned().unwrap_or(json!([])) }
                if p.get("animeOn").and_then(Value::as_bool) != Some(false) {
                    Collection { title: if text(&p,"animeTitle").is_empty() {"Anime".into()} else { text(&p,"animeTitle") }, items: p.get("anime").cloned().unwrap_or(json!([])) }
                }
                if p.get("shopEnabled").and_then(Value::as_bool)==Some(true) {
                    section { class: "panel", style: "margin-top:14px",
                        h2 { if text(&p,"shopTitle").is_empty() { "Shop" } else { "{text(&p, \"shopTitle\")}" } }
                        p { class: "muted", "{text(&p, \"shopNote\")}" }
                        for item in p.get("products").and_then(Value::as_array).cloned().unwrap_or_default() {
                            div { class: "link", span { "{text(&item, \"name\")}" } strong { "{item.get(\"price\").and_then(Value::as_f64).unwrap_or(0.0)}" } }
                        }
                    }
                }
                if text(&p, "layout") == "builder" {
                    BuilderView { blocks: p.get("blocks").cloned().unwrap_or(json!([])) }
                }
                section { class: "panel", style: "margin-top:14px",
                    h2 { "Leave a note" }
                    textarea { placeholder: "Anonymous message", value: "{ask}", oninput: move |e| ask.set(e.value()) }
                    button { class: "btn", onclick: {
                        let slug = slug.clone();
                        move |_| {
                            let api = (ctx.api)();
                            let slug = slug.clone();
                            let textv = ask();
                            spawn(async move {
                                match api.post(&format!("/api/messages/{slug}"), None, json!({"text": textv})).await {
                                    Ok(_) => { ask.set(String::new()); flash(ctx.toast, "Sent"); }
                                    Err(e) => flash(ctx.toast, e.message),
                                }
                            });
                        }
                    }, "Send anonymously" }
                }
            }
        }
    }
}

#[component]
fn LinkSection(title: String, rows: Value) -> Element {
    let ctx = use_context::<Ctx>();
    let list = rows.as_array().cloned().unwrap_or_default();
    if list.is_empty() { return rsx! {}; }
    rsx! {
        section { class: "list",
            h2 { span { "{title}" } }
            ul { class: "tiles",
                for (i, row) in list.into_iter().enumerate() {
                    {
                        let value = text(&row, "value").trim().to_string();
                        let platform = text(&row, "platform").trim().to_string();
                        let href = if value.starts_with("http://") || value.starts_with("https://") { value.clone() } else { String::new() };
                        let mark = platform.chars().next().unwrap_or('•').to_string();
                        let n = format!("{:02}", i + 1);
                        rsx! {
                            li { class: "tile-row",
                                if href.is_empty() {
                                    button { class: "tile", r#type: "button", onclick: {
                                        let value = value.clone();
                                        let platform = platform.clone();
                                        move |_| {
                                            copy_value(value.clone());
                                            flash(ctx.toast, format!("{platform} copied"));
                                        }
                                    },
                                        span { class: "n", "{n}" }
                                        span { class: "ico", "{mark}" }
                                        span { class: "txt", b { "{platform}" } small { "{value}" } }
                                        span { class: "go", "Copy" }
                                    }
                                } else {
                                    a { class: "tile", href: "{href}", target: "_blank", rel: "noopener noreferrer",
                                        span { class: "n", "{n}" }
                                        span { class: "ico", "{mark}" }
                                        span { class: "txt", b { "{platform}" } small { "{value}" } }
                                        span { class: "go", "Open" }
                                    }
                                    button { class: "tile-copy", r#type: "button", aria_label: "Copy {platform}", onclick: {
                                        let value = value.clone();
                                        let platform = platform.clone();
                                        move |_| {
                                            copy_value(value.clone());
                                            flash(ctx.toast, format!("{platform} copied"));
                                        }
                                    }, "⧉" }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

fn copy_value(value: String) {
    spawn(async move {
        let script = format!("navigator.clipboard.writeText({})", serde_json::to_string(&value).unwrap_or_else(|_| "\"\"".into()));
        let _ = document::eval(&script).await;
    });
}

#[component]
fn Collection(title: String, items: Value) -> Element {
    let mut ctx = use_context::<Ctx>();
    let list = items.as_array().cloned().unwrap_or_default();
    if list.is_empty() { return rsx! {}; }
    rsx! {
        section { class: "panel", style: "margin-top:14px",
            h2 { "{title}" }
            div { class: "grid",
                for item in list {
                    button { class: "card panel", onclick: {
                        let item = item.clone();
                        move |_| ctx.now.set(Some(item.clone()))
                    },
                        strong { "{text(&item, \"title\")}" }
                        p { class: "muted", "{text(&item, \"artist\")}{text(&item, \"status\")}" }
                    }
                }
            }
        }
    }
}

#[component]
fn BuilderView(blocks: Value) -> Element {
    rsx! {
        div { class: "canvas", style: "margin-top:14px",
            for b in blocks.as_array().cloned().unwrap_or_default() {
                div { class: "block", style: "left:{num(&b,\"x\")}px;top:{num(&b,\"y\")}px;width:{num(&b,\"w\")}px;height:{num(&b,\"h\")}px;color:{text(&b,\"c\")}",
                    "{text(&b, \"txt\")}"
                }
            }
        }
    }
}

#[component]
fn Player(track: Value) -> Element {
    let mut ctx = use_context::<Ctx>();
    let audio = text(&track, "audio");
    let url = text(&track, "url");
    let yt = mid_core::links::youtube_id(&url);
    rsx! {
        div { class: "player panel",
            div {
                strong { if text(&track,"title").is_empty() { "Now playing" } else { "{text(&track, \"title\")}" } }
                p { class: "muted", "{text(&track, \"artist\")}" }
            }
            if !audio.is_empty() {
                audio { controls: true, src: "{audio}" }
            } else if !yt.is_empty() {
                a { class: "btn ghost", href: "https://www.youtube.com/watch?v={yt}", target: "_blank", "Play on YouTube" }
            } else if !url.is_empty() {
                a { class: "btn ghost", href: "{url}", target: "_blank", "Open track" }
            }
            Lyrics { title: text(&track, "title"), artist: text(&track, "artist") }
            button { class: "btn ghost", onclick: move |_| ctx.now.set(None), "Close" }
        }
    }
}

#[component]
fn Lyrics(title: String, artist: String) -> Element {
    let ctx = use_context::<Ctx>();
    let mut line = use_signal(String::new);
    use_effect(move || {
        let api = (ctx.api)();
        let title = title.clone();
        let artist = artist.clone();
        spawn(async move {
            if title.is_empty() { return; }
            let path = format!("search?track_name={title}&artist_name={artist}");
            if let Ok(v) = api.get(&format!("/api/lyrics?p={}", urlencoding::encode_stub(&path)), None).await {
                let first = v.as_array().and_then(|a| a.first()).cloned().unwrap_or(json!({}));
                let lyric = text(&first, "plainLyrics");
                line.set(lyric.lines().next().unwrap_or("").to_string());
            }
        });
    });
    rsx! { span { class: "muted", "{line}" } }
}

mod urlencoding {
    pub fn encode_stub(s: &str) -> String { s.replace(' ', "%20").replace('&', "%26") }
}

#[component]
fn Studio() -> Element {
    let mut ctx = use_context::<Ctx>();
    let mut draft = use_signal(|| json!({}));
    let mut note = use_signal(String::new);
    let mut tab = use_signal(|| "identity".to_string());
    use_effect(move || {
        if let Some(p) = (ctx.me)() { draft.set(p); }
    });
    if (ctx.session)().is_none() {
        return rsx! { h1 { "Studio" } p { "Log in to edit your card." } Link { to: Route::Login {}, class: "btn", "Log in" } };
    }
    let d = draft();
    rsx! {
        h1 { "Studio" }
        p { class: "lede", "Edit your card, then publish. Changes stay private until you publish." }
        div { class: "tabs",
            for name in ["identity", "links", "look", "music", "anime", "shop", "contact"] {
                button { class: if tab()==name {"chip on"} else {"chip"}, onclick: move |_| tab.set(name.to_string()), "{name}" }
            }
        }
        div { class: "panel",
            if tab()=="identity" {
                Field { label: "Name", value: text(&d, "name"), onchange: move |v| set_field(&mut draft, "name", v) }
                Field { label: "Role", value: text(&d, "role"), onchange: move |v| set_field(&mut draft, "role", v) }
                label { class: "field", span { "Bio" } textarea { value: "{text(&d, \"bio\")}", oninput: move |e| set_field(&mut draft, "bio", e.value()) } }
                Field { label: "City", value: text(&d, "city"), onchange: move |v| set_field(&mut draft, "city", v) }
                Field { label: "Country", value: text(&d, "country"), onchange: move |v| set_field(&mut draft, "country", v) }
                Field { label: "Avatar URL", value: text(&d, "avatar"), onchange: move |v| set_field(&mut draft, "avatar", v) }
                Field { label: "Banner URL", value: text(&d, "banner"), onchange: move |v| set_field(&mut draft, "banner", v) }
                Field { label: "Status", value: text(&d, "statusText"), onchange: move |v| set_field(&mut draft, "statusText", v) }
            }
            if tab()=="links" {
                PairList { label: "Games", rows: d.get("gaming").cloned().unwrap_or(json!([])), onchange: move |v| set_value(&mut draft, "gaming", v) }
                PairList { label: "Socials", rows: d.get("channels").cloned().unwrap_or(json!([])), onchange: move |v| set_value(&mut draft, "channels", v) }
            }
            if tab()=="look" {
                Field { label: "Layout (basic, star, deck, builder)", value: text(&d, "layout"), onchange: move |v| set_field(&mut draft, "layout", v) }
                Field { label: "Theme", value: text(&d, "theme"), onchange: move |v| set_field(&mut draft, "theme", v) }
                Field { label: "Accent", value: text(&d, "accent"), onchange: move |v| set_field(&mut draft, "accent", v) }
                Field { label: "Frame", value: text(&d, "frame"), onchange: move |v| set_field(&mut draft, "frame", v) }
                Field { label: "Avatar decoration", value: text(&d, "avatarDeco"), onchange: move |v| set_field(&mut draft, "avatarDeco", v) }
                Field { label: "Card tag", value: text(&d, "cardTag"), onchange: move |v| set_field(&mut draft, "cardTag", v) }
            }
            if tab()=="music" {
                Field { label: "Featured YouTube or song link", value: text(&d, "spotify"), onchange: move |v| set_field(&mut draft, "spotify", v) }
                Field { label: "Music section title", value: text(&d, "musicTitle"), onchange: move |v| set_field(&mut draft, "musicTitle", v) }
                MusicEditor { items: d.get("musicLikes").cloned().unwrap_or(json!([])), onchange: move |v| set_value(&mut draft, "musicLikes", v) }
            }
            if tab()=="anime" {
                AnimeEditor { items: d.get("anime").cloned().unwrap_or(json!([])), onchange: move |v| set_value(&mut draft, "anime", v) }
            }
            if tab()=="shop" {
                Field { label: "Shop title", value: text(&d, "shopTitle"), onchange: move |v| set_field(&mut draft, "shopTitle", v) }
                Field { label: "WhatsApp", value: text(&d, "shopWhatsApp"), onchange: move |v| set_field(&mut draft, "shopWhatsApp", v) }
                Field { label: "Donate link", value: text(&d, "donate"), onchange: move |v| set_field(&mut draft, "donate", v) }
                label { class: "row", input { r#type: "checkbox", checked: d.get("shopEnabled").and_then(Value::as_bool).unwrap_or(false), onchange: move |e| set_value(&mut draft, "shopEnabled", json!(e.checked())) } "Show shop on card" }
            }
            if tab()=="contact" {
                Field { label: "Phone", value: text(&d, "contactPhone"), onchange: move |v| set_field(&mut draft, "contactPhone", v) }
                Field { label: "Email", value: text(&d, "contactEmail"), onchange: move |v| set_field(&mut draft, "contactEmail", v) }
                Field { label: "Footer", value: text(&d, "footerText"), onchange: move |v| set_field(&mut draft, "footerText", v) }
            }
            p { class: "err", "{note}" }
            div { class: "row",
                button { class: "btn", onclick: move |_| {
                    let api = (ctx.api)();
                    let s = (ctx.session)();
                    let body = draft();
                    spawn(async move {
                        match api.put("/api/me", s.as_ref(), body).await {
                            Ok(v) => { ctx.me.set(v.get("profile").cloned()); note.set("Published.".into()); }
                            Err(e) => note.set(e.message),
                        }
                    });
                }, "Publish" }
                Link { to: Route::Builder {}, class: "btn ghost", "Open builder" }
                Link { to: Route::Inbox {}, class: "btn ghost", "Anonymous inbox" }
                Link { to: Route::Manage {}, class: "btn ghost", "Seller tools" }
                if (ctx.me)().and_then(|p| p.get("slug").and_then(Value::as_str).map(|s| s=="maple")).unwrap_or(false) || mid_core::is_owner_email(&(ctx.session)().map(|s| s.email).unwrap_or_default()) {
                    Link { to: Route::Reports {}, class: "btn ghost", "Reports and badges" }
                }
            }
        }
    }
}

fn set_field(draft: &mut Signal<Value>, key: &str, value: String) {
    set_value(draft, key, json!(value));
}
fn set_value(draft: &mut Signal<Value>, key: &str, value: Value) {
    let mut next = draft();
    if let Some(obj) = next.as_object_mut() { obj.insert(key.into(), value); }
    draft.set(next);
}

#[component]
fn Field(label: String, value: String, onchange: EventHandler<String>) -> Element {
    rsx! { label { class: "field", span { "{label}" } input { value: "{value}", oninput: move |e| onchange.call(e.value()) } } }
}

#[component]
fn PairList(label: String, rows: Value, onchange: EventHandler<Value>) -> Element {
    let mut list = use_signal(|| rows.as_array().cloned().unwrap_or_default());
    rsx! {
        h3 { "{label}" }
        for (i, row) in list().into_iter().enumerate() {
            div { class: "row",
                input { value: "{text(&row, \"platform\")}", oninput: move |e| {
                    let mut next = list();
                    next[i]["platform"] = json!(e.value());
                    list.set(next.clone());
                    onchange.call(json!(next));
                }}
                input { value: "{text(&row, \"value\")}", oninput: move |e| {
                    let mut next = list();
                    next[i]["value"] = json!(e.value());
                    list.set(next.clone());
                    onchange.call(json!(next));
                }}
            }
        }
        button { class: "btn ghost", onclick: move |_| {
            let mut next = list();
            next.push(json!({"platform":"", "value":""}));
            list.set(next.clone());
            onchange.call(json!(next));
        }, "Add" }
    }
}

#[component]
fn MusicEditor(items: Value, onchange: EventHandler<Value>) -> Element {
    let ctx = use_context::<Ctx>();
    let mut list = use_signal(|| items.as_array().cloned().unwrap_or_default());
    let mut link = use_signal(String::new);
    rsx! {
        h3 { "Music I like" }
        div { class: "row",
            input { placeholder: "YouTube or Spotify link", value: "{link}", oninput: move |e| link.set(e.value()) }
            button { class: "btn", onclick: move |_| {
                let api = (ctx.api)();
                let raw = link();
                spawn(async move {
                    let meta = if raw.contains("spotify") {
                        api.get(&format!("/api/spotify-meta?url={raw}"), None).await.unwrap_or(json!({}))
                    } else {
                        api.get(&format!("/api/yt-meta?url={raw}"), None).await.unwrap_or(json!({}))
                    };
                    let mut next = list();
                    next.push(json!({"url": text(&meta, "url"), "title": text(&meta, "title"), "artist": text(&meta, "artist"), "art": text(&meta, "art")}));
                    list.set(next.clone());
                    onchange.call(json!(next));
                    link.set(String::new());
                });
            }, "Add" }
            button { class: "btn ghost", onclick: move |_| {
                let api = (ctx.api)();
                let raw = link();
                spawn(async move {
                    if let Ok(v) = api.get(&format!("/api/album-tracks?url={raw}"), None).await {
                        let mut next = list();
                        next.extend(v.get("tracks").and_then(Value::as_array).cloned().unwrap_or_default());
                        list.set(next.clone());
                        onchange.call(json!(next));
                    }
                });
            }, "Split album" }
        }
        for item in list() { p { "{text(&item, \"title\")} — {text(&item, \"artist\")}" } }
    }
}

#[component]
fn AnimeEditor(items: Value, onchange: EventHandler<Value>) -> Element {
    let ctx = use_context::<Ctx>();
    let mut list = use_signal(|| items.as_array().cloned().unwrap_or_default());
    let mut q = use_signal(String::new);
    let mut hits = use_signal(Vec::<Value>::new);
    rsx! {
        h3 { "Anime" }
        div { class: "row",
            input { placeholder: "Search AniList", value: "{q}", oninput: move |e| q.set(e.value()) }
            button { class: "btn", onclick: move |_| {
                let api = (ctx.api)();
                let query = q();
                spawn(async move {
                    if let Ok(v) = api.get(&format!("/api/anilist?q={query}"), None).await {
                        hits.set(v.get("results").and_then(Value::as_array).cloned().unwrap_or_default());
                    }
                });
            }, "Search" }
        }
        for hit in hits() {
            button { class: "link", onclick: {
                let hit = hit.clone();
                move |_| {
                    let title = hit.pointer("/title/english").or(hit.pointer("/title/romaji")).and_then(Value::as_str).unwrap_or("Untitled");
                    let mut next = list();
                    next.push(json!({
                        "id": hit.get("id"), "title": title, "cover": hit.pointer("/coverImage/large"),
                        "year": hit.get("seasonYear"), "eps": hit.get("episodes"), "format": hit.get("format"),
                        "genres": hit.get("genres"), "score": hit.get("averageScore"), "status": "watching"
                    }));
                    list.set(next.clone());
                    onchange.call(json!(next));
                }
            }, "{hit.pointer(\"/title/romaji\").and_then(Value::as_str).unwrap_or(\"Anime\")}" }
        }
        for item in list() { p { "{text(&item, \"title\")} · {text(&item, \"status\")}" } }
    }
}

#[component]
fn Messages() -> Element {
    let ctx = use_context::<Ctx>();
    let mut threads = use_signal(Vec::<Value>::new);
    let mut note = use_signal(String::new);
    use_effect(move || {
        let api = (ctx.api)();
        let s = (ctx.session)();
        spawn(async move {
            match api.get("/api/forum/dms", s.as_ref()).await {
                Ok(v) => threads.set(v.get("threads").and_then(Value::as_array).cloned().unwrap_or_default()),
                Err(e) => note.set(e.message),
            }
        });
    });
    rsx! {
        h1 { "Messages" }
        p { class: "err", "{note}" }
        for t in threads() {
            Link { to: Route::Thread { slug: text(&t, "slug") }, class: "card post",
                strong { "{text(&t, \"name\")}" }
                p { class: "muted", "{text(&t, \"last\")}" }
            }
        }
    }
}

#[component]
fn Thread(slug: String) -> Element {
    let ctx = use_context::<Ctx>();
    let mut messages = use_signal(Vec::<Value>::new);
    let mut draft = use_signal(String::new);
    let mut note = use_signal(String::new);
    let slug_load = slug.clone();
    use_effect(move || {
        let api = (ctx.api)();
        let s = (ctx.session)();
        let slug = slug_load.clone();
        spawn(async move {
            match api.get(&format!("/api/forum/dms/{slug}"), s.as_ref()).await {
                Ok(v) => messages.set(v.get("messages").and_then(Value::as_array).cloned().unwrap_or_default()),
                Err(e) => note.set(e.message),
            }
        });
    });
    rsx! {
        h1 { "Chat" }
        p { class: "err", "{note}" }
        for m in messages() {
            p { class: if m.get("mine").and_then(Value::as_bool)==Some(true) {"ok"} else {""}, "{text(&m, \"body\")}" }
        }
        div { class: "row",
            input { value: "{draft}", oninput: move |e| draft.set(e.value()), placeholder: "Message" }
            button { class: "btn", onclick: {
                let slug = slug.clone();
                move |_| {
                    let api = (ctx.api)();
                    let s = (ctx.session)();
                    let slug = slug.clone();
                    let body = draft();
                    spawn(async move {
                        let _ = api.post(&format!("/api/forum/dms/{slug}"), s.as_ref(), json!({"body": body})).await;
                        draft.set(String::new());
                        if let Ok(v) = api.get(&format!("/api/forum/dms/{slug}"), s.as_ref()).await {
                            messages.set(v.get("messages").and_then(Value::as_array).cloned().unwrap_or_default());
                        }
                    });
                }
            }, "Send" }
        }
    }
}

#[component]
fn Alerts() -> Element {
    let ctx = use_context::<Ctx>();
    let mut items = use_signal(Vec::<Value>::new);
    use_effect(move || {
        let api = (ctx.api)();
        let s = (ctx.session)();
        spawn(async move {
            if let Ok(v) = api.get("/api/forum/notifications", s.as_ref()).await {
                items.set(v.get("items").and_then(Value::as_array).cloned().unwrap_or_default());
                let _ = api.post("/api/forum/notifications/read", s.as_ref(), json!({})).await;
            }
        });
    });
    rsx! {
        h1 { "Alerts" }
        for item in items() {
            article { class: "card post",
                strong { "{text(&item, \"actor_name\")}" }
                p { "{text(&item, \"kind\")} · {text(&item, \"post_title\")}" }
                p { class: "muted", "{text(&item, \"snippet\")}" }
            }
        }
    }
}

#[component]
fn Inbox() -> Element {
    let ctx = use_context::<Ctx>();
    let mut items = use_signal(Vec::<Value>::new);
    use_effect(move || {
        let api = (ctx.api)();
        let s = (ctx.session)();
        spawn(async move {
            if let Ok(v) = api.get("/api/messages", s.as_ref()).await {
                items.set(v.get("messages").and_then(Value::as_array).cloned().unwrap_or_default());
            }
        });
    });
    rsx! {
        h1 { "Anonymous inbox" }
        for m in items() {
            article { class: "card post",
                p { "{text(&m, \"body\")}" }
                if !text(&m, "drawing").is_empty() { img { src: "{text(&m, \"drawing\")}", style: "max-width:100%;border-radius:12px" } }
                button { class: "btn ghost", onclick: {
                    let id = text(&m, "id");
                    move |_| {
                        let api = (ctx.api)();
                        let s = (ctx.session)();
                        let id = id.clone();
                        spawn(async move { let _ = api.delete(&format!("/api/messages/{id}"), s.as_ref()).await; });
                    }
                }, "Delete" }
            }
        }
    }
}

#[component]
fn Reports() -> Element {
    let ctx = use_context::<Ctx>();
    let mut items = use_signal(Vec::<Value>::new);
    let mut slug = use_signal(String::new);
    let mut note = use_signal(String::new);
    use_effect(move || {
        let api = (ctx.api)();
        let s = (ctx.session)();
        spawn(async move {
            if let Ok(v) = api.get("/api/forum/reports", s.as_ref()).await {
                items.set(v.get("items").and_then(Value::as_array).cloned().unwrap_or_default());
            }
        });
    });
    rsx! {
        h1 { "Owner tools" }
        div { class: "panel",
            h2 { "Badges" }
            input { placeholder: "Profile link", value: "{slug}", oninput: move |e| slug.set(e.value()) }
            div { class: "row",
                button { class: "btn", onclick: move |_| badge(ctx, slug(), true, false, note), "Give tick" }
                button { class: "btn ghost", onclick: move |_| badge(ctx, slug(), false, true, note), "Give crown" }
            }
            p { "{note}" }
        }
        for item in items() {
            article { class: "card post",
                p { "{text(&item, \"kind\")} · {text(&item, \"reason\")}" }
            }
        }
    }
}

fn badge(ctx: Ctx, slug: String, verified: bool, crown: bool, mut note: Signal<String>) {
    let api = (ctx.api)();
    let s = (ctx.session)();
    spawn(async move {
        match api.post(&format!("/api/badges/{slug}"), s.as_ref(), json!({"verified": verified, "crown": crown, "musicArtist": false, "seller": false})).await {
            Ok(_) => note.set("Badge saved.".into()),
            Err(e) => note.set(e.message),
        }
    });
}

#[component]
fn Market() -> Element {
    let ctx = use_context::<Ctx>();
    let mut items = use_signal(Vec::<Value>::new);
    let mut note = use_signal(|| "Loading…".to_string());
    use_effect(move || {
        let api = (ctx.api)();
        spawn(async move {
            match api.get("/api/market", None).await {
                Ok(v) => { items.set(v.get("products").and_then(Value::as_array).cloned().unwrap_or_default()); note.set(String::new()); }
                Err(e) => note.set(e.message),
            }
        });
    });
    rsx! {
        h1 { "Marketplace" }
        p { class: "lede", "Digital items from M-ID sellers. Pay the seller’s QR, then download when payment is confirmed." }
        p { class: "muted", "{note}" }
        if items().is_empty() && note().is_empty() {
            p { class: "muted", "No items listed right now." }
        }
        div { class: "grid",
            for item in items() {
                Link { to: Route::Item { id: text(&item, "id") }, class: "card panel",
                    h3 { "{text(&item, \"title\")}" }
                    p { class: "muted", "{text(&item, \"sellerName\")}" }
                    strong { "RM {num(&item, \"price\")}" }
                }
            }
        }
    }
}

#[component]
fn Item(id: String) -> Element {
    let ctx = use_context::<Ctx>();
    let mut item = use_signal(|| None::<Value>);
    let mut name = use_signal(String::new);
    let mut email = use_signal(String::new);
    let mut order = use_signal(|| None::<Value>);
    let mut note = use_signal(String::new);
    use_effect({
        let id = id.clone();
        move || {
            let api = (ctx.api)();
            let id = id.clone();
            spawn(async move {
                if let Ok(v) = api.get(&format!("/api/market?id={id}"), None).await {
                    item.set(v.get("products").and_then(Value::as_array).and_then(|a| a.first()).cloned());
                }
            });
        }
    });
    rsx! {
        if let Some(p) = item() {
            h1 { "{text(&p, \"title\")}" }
            p { class: "lede", "{text(&p, \"description\")}" }
            p { "RM {num(&p, \"price\")} · {text(&p, \"sellerName\")}" }
            if order().is_none() {
                div { class: "panel",
                    input { placeholder: "Your name", value: "{name}", oninput: move |e| name.set(e.value()) }
                    input { placeholder: "Email", value: "{email}", oninput: move |e| email.set(e.value()) }
                    button { class: "btn", onclick: {
                        let id = id.clone();
                        move |_| {
                            let api = (ctx.api)();
                            let id = id.clone();
                            let payload = json!({"productId": id, "name": name(), "email": email()});
                            spawn(async move {
                                match api.post("/api/orders", None, payload).await {
                                    Ok(v) => order.set(Some(v)),
                                    Err(e) => note.set(e.message),
                                }
                            });
                        }
                    }, "Place order" }
                }
            }
        }
        if let Some(o) = order() {
            div { class: "panel",
                h2 { "Pay {text(&o, \"amountText\")}" }
                p { "Order {text(&o, \"orderId\")}" }
                if !text(&o, "qrUrl").is_empty() { img { src: "{text(&o, \"qrUrl\")}", style: "width:220px;background:white;border-radius:16px" } }
                button { class: "btn", onclick: move |_| {
                    let api = (ctx.api)();
                    let id = text(&o, "orderId");
                    spawn(async move {
                        if let Ok(v) = api.get(&format!("/api/order?id={id}"), None).await {
                            if text(&v, "status") == "paid" { note.set(format!("Paid. {}", text(&v, "downloadUrl"))); }
                            else { note.set(format!("Status: {}", text(&v, "status"))); }
                        }
                    });
                }, "Check payment" }
            }
        }
        p { class: "muted", "{note}" }
    }
}

#[component]
fn Manage() -> Element {
    let ctx = use_context::<Ctx>();
    let mut items = use_signal(Vec::<Value>::new);
    let mut title = use_signal(String::new);
    let mut price = use_signal(|| "1".to_string());
    let mut path = use_signal(String::new);
    let mut note = use_signal(String::new);
    let reload = move || {
        let api = (ctx.api)();
        let s = (ctx.session)();
        spawn(async move {
            match api.get("/api/manage", s.as_ref()).await {
                Ok(v) => items.set(v.get("products").and_then(Value::as_array).cloned().unwrap_or_default()),
                Err(e) => note.set(e.message),
            }
        });
    };
    use_effect(move || reload());
    rsx! {
        h1 { "Seller tools" }
        p { class: "lede", "Add the file path already uploaded to the digital-goods bucket, then publish the item." }
        div { class: "panel",
            input { placeholder: "Title", value: "{title}", oninput: move |e| title.set(e.value()) }
            input { placeholder: "Price RM", value: "{price}", oninput: move |e| price.set(e.value()) }
            input { placeholder: "File path in digital-goods", value: "{path}", oninput: move |e| path.set(e.value()) }
            button { class: "btn", onclick: move |_| {
                let api = (ctx.api)();
                let s = (ctx.session)();
                let body = json!({"title": title(), "price_ringgit": price(), "file_path": path(), "description": ""});
                spawn(async move {
                    match api.post("/api/manage", s.as_ref(), body).await {
                        Ok(_) => reload(),
                        Err(e) => note.set(e.message),
                    }
                });
            }, "Add item" }
        }
        p { class: "err", "{note}" }
        for item in items() {
            article { class: "card post",
                strong { "{text(&item, \"title\")}" }
                p { "RM {num(&item, \"price_ringgit\")} · {text(&item, \"file_path\")}" }
            }
        }
    }
}

#[component]
fn Builder() -> Element {
    let mut ctx = use_context::<Ctx>();
    let mut blocks = use_signal(Vec::<Value>::new);
    let mut txt = use_signal(|| "Your text".to_string());
    use_effect(move || {
        if let Some(p) = (ctx.me)() {
            blocks.set(p.get("blocks").and_then(Value::as_array).cloned().unwrap_or_default());
        }
    });
    rsx! {
        h1 { "Builder" }
        p { class: "lede", "Place text on a free canvas, then publish it with the rest of your card." }
        div { class: "row",
            input { value: "{txt}", oninput: move |e| txt.set(e.value()) }
            button { class: "btn", onclick: move |_| {
                let mut next = blocks();
                let y = 24 + (next.len() as i64)*48;
                next.push(json!({"id": format!("b{}", next.len()), "t": "text", "x": 24, "y": y, "w": 240, "h": 40, "txt": txt(), "c": "#f4f1ea", "fs": 22}));
                blocks.set(next);
            }, "Add text" }
            button { class: "btn ghost", onclick: move |_| {
                let api = (ctx.api)();
                let s = (ctx.session)();
                let mut body = (ctx.me)().unwrap_or(json!({}));
                body["layout"] = json!("builder");
                body["blocks"] = json!(blocks());
                spawn(async move {
                    let _ = api.put("/api/me", s.as_ref(), body).await;
                    flash(ctx.toast, "Builder published");
                });
            }, "Publish canvas" }
        }
        BuilderView { blocks: json!(blocks()) }
    }
}

#[component]
fn Spotify() -> Element {
    rsx! {
        h1 { "Spotify" }
        p { class: "lede", "Return to M-ID after connecting Spotify. Full playback uses the listener’s own Spotify account." }
        Link { to: Route::Home {}, class: "btn", "Back to M-ID" }
    }
}

#[component]
fn Settings() -> Element {
    let mut ctx = use_context::<Ctx>();
    let mut base = use_signal(|| (ctx.api)().base.clone());
    rsx! {
        h1 { "Settings" }
        p { class: "lede", "The Android app talks to the M-ID server. Use the live site, or a local server while testing." }
        label { class: "field", span { "Server" }
            input { value: "{base}", oninput: move |e| base.set(e.value()) }
        }
        button { class: "btn", onclick: move |_| {
            crate::store::save_api_base(&base());
            ctx.api.set(Api::new());
            flash(ctx.toast, "Server saved");
        }, "Save server" }
        Link { to: Route::Inbox {}, class: "btn ghost", "Anonymous inbox" }
        Link { to: Route::Messages {}, class: "btn ghost", "Messages" }
    }
}
