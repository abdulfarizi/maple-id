use crate::api::{num, text, Api};
use crate::store::{load_mode, load_session, save_mode, save_session, Session};
use dioxus::prelude::*;
use serde_json::{json, Value};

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
    #[route("/groups/:id")]
    GroupThread { id: String },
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
    widget: Signal<bool>,
}

#[component]
pub fn App() -> Element {
    let api = use_signal(Api::new);
    let mut session = use_signal(load_session);
    let mut me = use_signal(|| None::<Value>);
    let mode = use_signal(load_mode);
    let toast = use_signal(String::new);
    let now = use_signal(|| None::<Value>);
    let menu = use_signal(|| false);
    let compose = use_signal(|| false);
    let feed_tick = use_signal(|| 0u32);
    let widget = use_signal(|| false);
    use_context_provider(|| Ctx { api, session, me, mode, toast, now, menu, compose, feed_tick, widget });

    use_effect(move || {
        let api = api();
        let mut session_sig = session;
        let session = session();
        spawn(async move {
            let _ = document::eval("window.__midStarIntro && window.__midStarIntro()").await;
            if let Ok(done) = document::eval("window.__midGoogleFinish ? window.__midGoogleFinish() : ''").await {
                let packed = done.as_str().unwrap_or("").to_string();
                if let Ok(parsed) = serde_json::from_str::<Value>(&packed) {
                    let token = parsed.get("access_token").and_then(Value::as_str).unwrap_or("").to_string();
                    let refresh = parsed.get("refresh_token").and_then(Value::as_str).unwrap_or("").to_string();
                    if !token.is_empty() {
                        let next = Session { access_token: token, refresh_token: refresh, email: String::new() };
                        save_session(Some(&next));
                        session_sig.set(Some(next.clone()));
                        let _ = document::eval("history.replaceState(null,'',location.pathname)").await;
                        if let Ok(v) = api.get("/api/me", Some(&next)).await {
                            *me.write() = v.get("profile").cloned().filter(|p| !p.is_null());
                        }
                        return;
                    }
                }
            }
            if let Ok(raw) = document::eval("(function(){var h=location.hash.charAt(0)==='#'?location.hash.slice(1):'';var p=new URLSearchParams(h);return JSON.stringify({access:p.get('access_token')||'',refresh:p.get('refresh_token')||''})})()").await {
                let parsed: Value = serde_json::from_str(raw.as_str().unwrap_or("{}")).unwrap_or(json!({}));
                let token = parsed.get("access").and_then(Value::as_str).unwrap_or("").to_string();
                let refresh = parsed.get("refresh").and_then(Value::as_str).unwrap_or("").to_string();
                if !token.is_empty() {
                    let next = Session { access_token: token, refresh_token: refresh, email: String::new() };
                    save_session(Some(&next));
                    session_sig.set(Some(next.clone()));
                    let _ = document::eval("history.replaceState(null,'',location.pathname+location.search)").await;
                    if let Ok(v) = api.get("/api/me", Some(&next)).await {
                        *me.write() = v.get("profile").cloned().filter(|p| !p.is_null());
                    }
                    return;
                }
            }
            if let Some(s) = session {
                if let Ok(v) = api.get("/api/me", Some(&s)).await {
                    *me.write() = v.get("profile").cloned().filter(|p| !p.is_null());
                }
            }
        });
    });

    rsx! {
        document::Link { rel: "icon", href: "/favicon.png" }
        document::Link { rel: "apple-touch-icon", href: "/apple-icon.png" }
        document::Link { rel: "stylesheet", href: "/old/maple-mode.css" }
        document::Link { rel: "stylesheet", href: "https://cdnjs.cloudflare.com/ajax/libs/font-awesome/6.5.1/css/all.min.css" }
        document::Link { rel: "preconnect", href: "https://fonts.googleapis.com" }
        document::Link { rel: "stylesheet", href: "https://fonts.googleapis.com/css2?family=Inter:wght@400;500;600;700&family=Bricolage+Grotesque:opsz,wght@12..96,400;12..96,700&family=Geist:wght@300;400;500;600&family=Geist+Mono:wght@400;500&family=Unbounded:wght@600;700&family=Manrope:wght@400;500;600;700&family=Space+Grotesk:wght@500;600;700&display=swap" }
        document::Link { rel: "stylesheet", href: "/old/maple-badges.css" }
        document::Link { rel: "stylesheet", href: "/old/index-bhqqsojp.css" }
        document::Link { rel: "stylesheet", href: "/old/maple.css" }
        document::Link { rel: "stylesheet", href: "/old/themes.css" }
        document::Link { rel: "stylesheet", href: "/old/maple-theme.css" }
        document::Link { rel: "stylesheet", href: "/old/glass.css" }
        document::Link { rel: "stylesheet", href: "/old/card-ui.css" }
        document::Link { rel: "stylesheet", href: "/old/maple-ui.css" }
        document::Link { rel: "stylesheet", href: "/old/maple-pay.css" }
        document::Script { src: "/old/qr-lib.js" }
        document::Script { src: "/old/maple-collections.js" }
        document::Script { src: "/old/maple-pay.js" }
        document::Script { src: "/old/maple-player.js" }
        document::Script { src: "/old/maple-frames.js" }
        document::Script { src: "/old/maple-deck.js" }
        document::Link { rel: "stylesheet", href: "/old/maple-pager.css" }
        document::Link { rel: "stylesheet", href: "/old/studio.css" }
        document::Link { rel: "stylesheet", href: "/old/maple-design.css" }
        document::Link { rel: "stylesheet", href: "/old/maple-shell.css" }
        document::Link { rel: "stylesheet", href: "/old/maple-m.css" }
        document::Link { rel: "stylesheet", href: "/old/maple-collections.css" }
        document::Link { rel: "stylesheet", href: "/old/maple-player.css" }
        document::Link { rel: "stylesheet", href: "/old/maple-perf.css" }
        document::Link { rel: "stylesheet", href: "/old/maple-header.css" }
        document::Link { rel: "stylesheet", href: "/old/maple-polish.css" }
        document::Link { rel: "stylesheet", href: "/old/maple-pc-profile.css" }
        document::Link { rel: "stylesheet", href: "/old/maple-status.css" }
        document::Link { rel: "stylesheet", href: "/old/maple-home.css" }
        document::Link { rel: "stylesheet", href: "/old/maple-home-2026.css" }
        document::Link { rel: "stylesheet", href: "/old/maple-deck.css" }
        document::Link { rel: "stylesheet", href: "/old/futura.css" }
        document::Link { rel: "stylesheet", href: "/old/maple-forum.css" }
        document::Link { rel: "stylesheet", href: "/old/compat.css" }
        document::Script { src: "/old/boot.js" }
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
    let route_key = format!("{route:?}");
    let mut seen_route = use_signal(String::new);
    if seen_route() != route_key { seen_route.set(route_key); }
    use_effect(move || {
        let mode = (ctx.mode)();
        let page = if seen_route().contains("Profile") { "card" } else { "" };
        spawn(async move {
            let script = format!("document.documentElement.setAttribute('data-mode','{mode}');document.body.classList.add('has-dock');document.body.dataset.page='{page}';if('{page}'!=='card'&&window.MaplePlayer&&window.MaplePlayer.setProfile)window.MaplePlayer.setProfile('card',null);");
            let _ = document::eval(&script).await;
        });
    });
    rsx! {
        div { class: "app", "data-mode": "{mode}",
            div { class: "grid-bg", "aria-hidden": "true" }
            header { class: "topbar",
                button { class: "sh-burger", id: "sh-burger", aria_label: "Open menu", aria_expanded: if menu_open { "true" } else { "false" }, onclick: move |_| ctx.menu.set(!(ctx.menu)()),
                    svg { view_box: "0 0 24 24", fill: "none",
                        path { d: "M4 7h16M4 12h16M4 17h10", stroke: "currentColor", stroke_width: "2.2", stroke_linecap: "round" }
                    }
                }
                Link { to: Route::Home {}, class: "brand", aria_label: "M-ID home",
                    img { class: "brand-emblem", src: "/maple-mid-emblem.png", alt: "", width: "740", height: "593" }
                    img { class: "brand-wordmark", src: "/maple-mid-wordmark.png", alt: "M-ID — Your Digital ID", width: "905", height: "316" }
                }
                div { class: "tb-end",
                    nav { id: "nav-actions",
                        if signed {
                            button { class: "pm-btn", id: "pm-btn", aria_label: "Private messages", title: "Messages", onclick: move |_| { nav.push(Route::Messages {}); },
                                svg { view_box: "0 0 24 24", fill: "none",
                                    rect { x: "3", y: "5.5", width: "18", height: "13", rx: "3", stroke: "currentColor", stroke_width: "2" }
                                    path { d: "M4.5 8 12 13.2 19.5 8", stroke: "currentColor", stroke_width: "2", stroke_linecap: "round" }
                                }
                            }
                            Link { to: Route::Studio {}, class: "btn btn-sm btn-accent", "Studio" }
                        } else {
                            Link { to: Route::Login {}, class: "nav-link", "data-auth": "login", "Log in" }
                            Link { to: Route::Login {}, class: "btn btn-sm btn-accent", "data-auth": "signup", "Get your ID" }
                        }
                        button { class: "mode-switch", aria_label: if mode == "light" { "Dark mode" } else { "Light mode" }, onclick: move |e| {
                            let next = if (ctx.mode)() == "light" { "dark" } else { "light" };
                            let _ = e;
                            spawn(async move {
                                let script = format!("document.documentElement.setAttribute('data-mode','{next}')");
                                let _ = document::eval(&script).await;
                            });
                            save_mode(next);
                            ctx.mode.set(next.to_string());
                        },
                            svg { class: "ms-sun", view_box: "0 0 24 24", fill: "none",
                                circle { cx: "12", cy: "12", r: "4", stroke: "currentColor", stroke_width: "2" }
                                path { d: "M12 3v2M12 19v2M4.2 4.2l1.4 1.4M18.4 18.4l1.4 1.4M3 12h2M19 12h2M4.2 19.8l1.4-1.4M18.4 5.6l1.4-1.4", stroke: "currentColor", stroke_width: "2", stroke_linecap: "round" }
                            }
                            svg { class: "ms-moon", view_box: "0 0 24 24", fill: "none",
                                path { d: "M16 13.2A6.2 6.2 0 0 1 10.8 8 6.4 6.4 0 1 0 16 13.2Z", stroke: "currentColor", stroke_width: "2", stroke_linejoin: "round" }
                            }
                        }
                    }
                }
            }
            div { class: if menu_open { "sh-scrim open" } else { "sh-scrim" }, "aria-hidden": if menu_open { "false" } else { "true" }, onclick: move |_| ctx.menu.set(false) }
            aside { class: if menu_open { "sh-drawer open" } else { "sh-drawer" }, role: "dialog", "aria-modal": "true", aria_label: "Menu", "aria-hidden": if menu_open { "false" } else { "true" },
                div { class: "sh-head",
                    Link { to: Route::Home {}, class: "brand sh-brand", aria_label: "M-ID home", onclick: move |_| ctx.menu.set(false),
                        img { class: "brand-emblem", src: "/maple-mid-emblem.png", alt: "" }
                        img { class: "brand-wordmark", src: "/maple-mid-wordmark.png", alt: "M-ID — Your Digital ID" }
                    }
                    button { class: "sh-x", aria_label: "Close menu", onclick: move |_| ctx.menu.set(false),
                        svg { view_box: "0 0 24 24", fill: "none",
                            path { d: "M6 6l12 12M18 6 6 18", stroke: "currentColor", stroke_width: "2.2", stroke_linecap: "round" }
                        }
                    }
                }
                nav { class: "sh-nav", aria_label: "Main",
                    p { class: "sh-sec", "Browse" }
                    Link { to: Route::Home {}, class: if matches!(route, Route::Home {}) { "sh-item on" } else { "sh-item" }, onclick: move |_| ctx.menu.set(false),
                        i { class: "fa-solid fa-house", "aria-hidden": "true" }
                        span { "Home" }
                    }
                    Link { to: Route::Explore {}, class: if matches!(route, Route::Explore {}) { "sh-item on" } else { "sh-item" }, onclick: move |_| ctx.menu.set(false),
                        i { class: "fa-solid fa-compass", "aria-hidden": "true" }
                        span { "Explore" }
                    }
                    Link { to: Route::Feed {}, class: if matches!(route, Route::Feed {}) { "sh-item on" } else { "sh-item" }, onclick: move |_| ctx.menu.set(false),
                        i { class: "fa-solid fa-comments", "aria-hidden": "true" }
                        span { "Feed" }
                    }
                    Link { to: Route::Market {}, class: if matches!(route, Route::Market {}) { "sh-item on" } else { "sh-item" }, onclick: move |_| ctx.menu.set(false),
                        i { class: "fa-solid fa-bag-shopping", "aria-hidden": "true" }
                        span { "Marketplace" }
                    }
                    if signed {
                        p { class: "sh-sec", "You" }
                        if let Some(slug) = (ctx.me)().and_then(|p| p.get("slug").and_then(Value::as_str).map(|s| s.to_string())) {
                            Link { to: Route::Profile { slug }, class: "sh-item", onclick: move |_| ctx.menu.set(false),
                                i { class: "fa-solid fa-id-card", "aria-hidden": "true" }
                                span { "My card" }
                            }
                        }
                        Link { to: Route::Studio {}, class: if matches!(route, Route::Studio {}) { "sh-item on" } else { "sh-item" }, onclick: move |_| ctx.menu.set(false),
                            i { class: "fa-solid fa-pen-ruler", "aria-hidden": "true" }
                            span { "Studio" }
                        }
                        Link { to: Route::Alerts {}, class: if matches!(route, Route::Alerts {}) { "sh-item on" } else { "sh-item" }, onclick: move |_| ctx.menu.set(false),
                            i { class: "fa-solid fa-bell", "aria-hidden": "true" }
                            span { "Alerts" }
                        }
                        Link { to: Route::Messages {}, class: if matches!(route, Route::Messages {}) { "sh-item on" } else { "sh-item" }, onclick: move |_| ctx.menu.set(false),
                            i { class: "fa-solid fa-envelope", "aria-hidden": "true" }
                            span { "Messages" }
                        }
                    }
                    p { class: "sh-sec", "More" }
                    button { class: "sh-item", r#type: "button", onclick: move |_| {
                        let next = if (ctx.mode)() == "light" { "dark" } else { "light" };
                        save_mode(next);
                        ctx.mode.set(next.to_string());
                    },
                        i { class: if mode == "light" { "fa-solid fa-moon" } else { "fa-solid fa-sun" }, "aria-hidden": "true" }
                        span { if mode == "light" { "Dark mode" } else { "Light mode" } }
                    }
                    Link { to: Route::Settings {}, class: if matches!(route, Route::Settings {}) { "sh-item on" } else { "sh-item" }, onclick: move |_| ctx.menu.set(false),
                        i { class: "fa-solid fa-gear", "aria-hidden": "true" }
                        span { "Settings" }
                    }
                }
                div { class: "sh-foot",
                    if signed {
                        button { class: "sh-item sh-out", r#type: "button", onclick: move |_| {
                            let api = (ctx.api)();
                            let s = (ctx.session)();
                            spawn(async move { let _ = api.post("/api/auth/logout", s.as_ref(), json!({})).await; });
                            save_session(None);
                            ctx.session.set(None);
                            ctx.me.set(None);
                            ctx.menu.set(false);
                        },
                            i { class: "fa-solid fa-arrow-right-from-bracket", "aria-hidden": "true" }
                            span { "Log out" }
                        }
                    } else {
                        Link { to: Route::Login {}, class: "btn btn-sm wide", onclick: move |_| ctx.menu.set(false), "Log in" }
                        Link { to: Route::Login {}, class: "btn btn-sm btn-accent wide", onclick: move |_| ctx.menu.set(false), "Get your ID" }
                    }
                }
            }
            main { id: "app", Outlet::<Route> {} }
            footer { class: "foot",
                img { class: "leaf-ico leaf-img", src: "/icon-192.png", alt: "", width: "30", height: "30" }
                span { "M-ID · Tap · Scan · Connect" }
            }
            nav { class: if (ctx.widget)() || (ctx.compose)() { "dock away" } else { "dock" }, aria_label: "Main",
                Link { to: Route::Home {}, class: if matches!(route, Route::Home {}) { "dock-i on" } else { "dock-i" },
                    i { class: "fa-solid fa-house" }
                    span { "Home" }
                }
                Link { to: Route::Explore {}, class: if matches!(route, Route::Explore {}) { "dock-i on" } else { "dock-i" },
                    i { class: "fa-solid fa-compass" }
                    span { "Explore" }
                }
                if signed {
                    button { class: "dock-post", r#type: "button", aria_label: "Create a post", title: "Create a post", onclick: move |_| { ctx.compose.set(true); ctx.widget.set(true); },
                        i { class: "fa-solid fa-plus", "aria-hidden": "true" }
                    }
                }
                {
                    let profile_to = (ctx.me)().and_then(|p| p.get("slug").and_then(Value::as_str).map(|s| Route::Profile { slug: s.to_string() })).unwrap_or(if signed { Route::Studio {} } else { Route::Login {} });
                    let profile_on = matches!(route, Route::Studio {} | Route::Profile { .. } | Route::Login {});
                    rsx! {
                        Link { to: profile_to, class: if profile_on { "dock-i on" } else { "dock-i" },
                            i { class: "fa-solid fa-user" }
                            span { "Profile" }
                        }
                    }
                }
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
    let mut media = use_signal(String::new);
    let mut note = use_signal(String::new);
    let nav = use_navigator();
    rsx! {
        div { class: "sheet", onclick: move |_| { ctx.compose.set(false); ctx.widget.set(false); },
            div { class: "sheet-card", onclick: move |e| e.stop_propagation(),
                h2 { "New post" }
                input { placeholder: "Title", value: "{title}", oninput: move |e| title.set(e.value()) }
                textarea { placeholder: "What are you sharing?", value: "{body}", oninput: move |e| body.set(e.value()) }
                input { placeholder: "Photo or video link", value: "{media}", oninput: move |e| media.set(e.value()) }
                label { class: "media-drop",
                    strong { "Add a picture or video" }
                    input { r#type: "file", accept: "image/*,video/*", onchange: move |_| {
                        spawn(async move {
                            if let Ok(v) = document::eval("(function(){var i=document.querySelector('.sheet-card input[type=file]');return i&&i.files&&i.files[0]?i.files[0].name:''})()").await {
                                let name = v.as_str().unwrap_or("").to_string();
                                if !name.is_empty() { note.set(format!("Ready: {name}")); }
                            }
                        });
                    } }
                }
                select { value: "{cat}", onchange: move |e| cat.set(e.value()),
                    option { value: "general", "General" }
                    option { value: "gaming", "Gaming" }
                    option { value: "showcase", "Showcase" }
                    option { value: "help", "Help" }
                }
                p { class: "err", "{note}" }
                div { class: "row",
                    button { class: "btn ghost", onclick: move |_| { ctx.compose.set(false); ctx.widget.set(false); }, "Cancel" }
                    button { class: "btn", onclick: move |_| {
                        let api = (ctx.api)();
                        let s = (ctx.session)();
                        let link = media();
                        let token = s.as_ref().map(|sess| sess.access_token.clone()).unwrap_or_default();
                        let title_text = title();
                        let body_text = body();
                        let category = cat();
                        spawn(async move {
                            let mut uploaded = link.trim().to_string();
                            let mut kind = if uploaded.ends_with(".mp4") || uploaded.ends_with(".webm") || uploaded.ends_with(".mov") { "vid" } else { "img" };
                            if uploaded.is_empty() {
                                let script = format!("(async function(){{var i=document.querySelector('.sheet-card input[type=file]');var f=i&&i.files&&i.files[0];if(!f)return '';var url=await window.__midUpload(f, {}, 'post');return (f.type.indexOf('video')===0?'vid|':'img|')+url;}})()", serde_json::to_string(&token).unwrap_or_else(|_| "\"\"".into()));
                                match document::eval(&script).await {
                                    Ok(v) => {
                                        let packed = v.as_str().unwrap_or("").to_string();
                                        if let Some((k, url)) = packed.split_once('|') {
                                            kind = if k == "vid" { "vid" } else { "img" };
                                            uploaded = url.to_string();
                                        }
                                    }
                                    Err(_) => {
                                        note.set("Could not upload that picture or video.".into());
                                        return;
                                    }
                                }
                            }
                            let text_body = if uploaded.is_empty() { body_text } else { format!("{body_text}\n[[{kind}:{uploaded}]]") };
                            let payload = json!({"title": title_text, "body": text_body, "category": category});
                            match api.post("/api/forum/posts", s.as_ref(), payload).await {
                                Ok(_) => {
                                    ctx.compose.set(false);
                                    ctx.widget.set(false);
                                    ctx.feed_tick.set((ctx.feed_tick)() + 1);
                                    nav.push(Route::Feed {});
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
    let my_slug = (ctx.me)().and_then(|p| p.get("slug").and_then(Value::as_str).map(|s| s.to_string()));
    let nav = use_navigator();
    rsx! {
        if logged {
            Feed {}
        } else {
        section { class: "hero maple-hero mh2", id: "maple-home",
            div { class: "mh2-aura", "aria-hidden": "true", i { "" } i { "" } i { "" } }
            div { class: "hero-copy",
                p { class: "mh2-pill", span { class: "mh2-dot", "aria-hidden": "true" } "Free digital ID for gamers & creators" }
                h1 { class: "mh-title",
                    span { "One digital ID for every" }
                    " "
                    span { class: "mh2-grad", "game handle, stream," }
                    " "
                    span { "and social." }
                }
                p { class: "lede", "Collect your Mobile Legends ID, Roblox name, Discord, streams and socials on one profile with your own link and QR code. Friends tap once to copy your ID, follow you or save your contact. No retyping, no screenshots." }
                if logged {
                    div { class: "hero-cta",
                        Link { to: Route::Studio {}, class: "btn btn-accent", "Open my Studio " i { class: "fa-solid fa-arrow-right" } }
                        if let Some(card) = my_slug.clone() {
                            Link { to: Route::Profile { slug: card.clone() }, class: "btn", "View m-id.site/{card}" }
                        }
                    }
                } else {
                    form { class: "claim mh2-claim", id: "claim-form", autocomplete: "off",
                        div { class: "mh2-field",
                            span { class: "mh2-prefix", "aria-hidden": "true", "m-id.site/" }
                            input { id: "claim-slug", name: "slug", placeholder: "yourname", maxlength: "30", spellcheck: "false", autocapitalize: "off", value: "{slug}", oninput: move |e| {
                                slug.set(e.value());
                                let api = (ctx.api)();
                                let value = e.value();
                                spawn(async move {
                                    if value.trim().is_empty() { status.set(String::new()); return; }
                                    match api.get(&format!("/api/slugs/{value}"), None).await {
                                        Ok(v) if v.get("available").and_then(Value::as_bool) == Some(true) => status.set("Available".into()),
                                        Ok(v) => status.set(text(&v, "reason")),
                                        Err(err) => status.set(err.message),
                                    }
                                });
                            } }
                            label { r#for: "claim-slug", class: "mh2-float-l", "Your M-ID link" }
                        }
                        button { class: "btn btn-accent mh2-go", r#type: "button", onclick: move |_| {
                            let value = slug();
                            #[cfg(target_arch = "wasm32")]
                            if let Some(store) = web_sys::window().and_then(|w| w.session_storage().ok().flatten()) {
                                let _ = store.set_item("dig:claim-prefill", &value);
                            }
                            #[cfg(not(target_arch = "wasm32"))]
                            {
                                let script = format!("sessionStorage.setItem('dig:claim-prefill', {})", serde_json::to_string(&value).unwrap_or_else(|_| "\"\"".into()));
                                spawn(async move { let _ = document::eval(&script).await; });
                            }
                            nav.push(Route::Login {});
                        }, "Claim my ID " i { class: "fa-solid fa-arrow-right" } }
                    }
                    p { class: if status() == "Available" { "slug-status ok" } else { "slug-status" }, id: "claim-status", "{status}" }
                    p { class: "claim-note", "Free to claim. Your link can't be changed later, so pick one you'll keep." }
                }
                ul { class: "mh2-proof",
                    li { i { class: "fa-solid fa-bolt" } "Live in about a minute" }
                    li { i { class: "fa-solid fa-qrcode" } "Link + QR code" }
                    li { i { class: "fa-solid fa-palette" } "Themes" }
                }
            }
            div { class: "stage",
                div { class: "mh2-ring", "aria-hidden": "true" }
                span { class: "mh2-demo", "aria-hidden": "true", "Example profile" }
                div { class: "hero-card", "aria-hidden": "true",
                    div { class: "card-page",
                        article { class: "idcard", "data-theme": "flame",
                            div { class: "idcard-banner",
                                div { class: "foil" }
                                span { class: "chip-tag", b { "ID" } " / 001" }
                                span { class: "status on", i { "" } "Online" }
                            }
                            div { class: "idcard-body",
                                div { class: "idcard-head",
                                    span { class: "visits", title: "Visits", i { class: "fa-solid fa-eye" } span { "128" } }
                                    div { class: "avatar", div { class: "avatar-inner", span { "M" } } }
                                    div { class: "who",
                                        h1 { "maplefox" }
                                        p { "Creator" }
                                    }
                                    button { class: "like", r#type: "button", aria_label: "Like this card",
                                        i { class: "fa-solid fa-heart" }
                                        span { "12" }
                                    }
                                }
                                p { class: "bio", "One link for every game ID and social handle." }
                                dl { class: "facts",
                                    div { dt { "Based in" } dd { "Kuala Lumpur" } }
                                    div { dt { "Their time" } dd { class: "mono", "—" } }
                                }
                                div { class: "mrz", "aria-hidden": "true",
                                    span { "MAPLE ID MAPLEFOX" }
                                    span { "2026 MAPLEFOX" }
                                }
                            }
                        }
                    }
                }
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
    use_effect(move || {
        spawn(async move {
            let mut prefill = String::new();
            #[cfg(target_arch = "wasm32")]
            if let Some(store) = web_sys::window().and_then(|w| w.session_storage().ok().flatten()) {
                prefill = store.get_item("dig:claim-prefill").ok().flatten().unwrap_or_default();
                let _ = store.remove_item("dig:claim-prefill");
            }
            #[cfg(not(target_arch = "wasm32"))]
            if let Ok(v) = document::eval("sessionStorage.getItem('dig:claim-prefill') || ''").await {
                prefill = v.as_str().unwrap_or("").trim_matches('"').to_string();
                let _ = document::eval("sessionStorage.removeItem('dig:claim-prefill')").await;
            }
            if !prefill.is_empty() {
                slug.set(prefill);
                mode.set("signup".into());
            }
        });
    });
    rsx! {
        section { class: "auth", id: "auth",
            div { class: "auth-tabs", role: "tablist",
                button { r#type: "button", role: "tab", aria_selected: mode()=="signup", onclick: move |_| mode.set("signup".into()), "Create account" }
                button { r#type: "button", role: "tab", aria_selected: mode()=="login" || mode()=="forgot", onclick: move |_| mode.set("login".into()), "Log in" }
            }
            div { id: "google-auth-wrap",
                button { class: "google-auth-btn", r#type: "button", onclick: move |_| {
                    spawn(async move {
                        let _ = document::eval("window.__midGoogle && window.__midGoogle()").await;
                    });
                },
                    svg { width: "18", height: "18", view_box: "0 0 48 48", "aria-hidden": "true",
                        path { fill: "#EA4335", d: "M24 9.5c3.5 0 6.6 1.2 9 3.5l6.7-6.7C35.6 2.4 30.2 0 24 0 14.6 0 6.5 5.4 2.6 13.2l7.8 6C12.3 13.5 17.7 9.5 24 9.5z" }
                        path { fill: "#4285F4", d: "M46.1 24.5c0-1.6-.1-3.1-.4-4.5H24v9h12.4c-.5 2.9-2.1 5.3-4.5 7l7 5.4c4.1-3.8 6.5-9.4 6.5-16.9z" }
                        path { fill: "#FBBC05", d: "M10.4 28.8c-.5-1.4-.8-2.9-.8-4.8s.3-3.4.8-4.8l-7.8-6C.9 16.5 0 20.1 0 24s.9 7.5 2.6 10.8l7.8-6z" }
                        path { fill: "#34A853", d: "M24 48c6.5 0 11.9-2.1 15.9-5.8l-7-5.4c-2.1 1.4-4.8 2.3-8.9 2.3-6.3 0-11.7-4-13.6-9.6l-7.8 6C6.5 42.6 14.6 48 24 48z" }
                    }
                    "Continue with Google"
                }
                p { class: "auth-or-line", "or" }
            }
            form { id: "auth-form",
                if mode() == "signup" {
                    div { class: "field",
                        label { r#for: "a-name", "Display name" }
                        input { id: "a-name", autocomplete: "name", placeholder: "Rizqi Hakim", value: "{name}", oninput: move |e| name.set(e.value()) }
                    }
                    div { class: "field",
                        label { r#for: "a-slug", "Your link" }
                        div { class: "prefix-input",
                            span { "m-id.site/" }
                            input { id: "a-slug", placeholder: "yourname", maxlength: "30", spellcheck: "false", autocomplete: "off", value: "{slug}", oninput: move |e| slug.set(e.value()) }
                        }
                    }
                }
                div { class: "field",
                    label { r#for: "a-email", "Email" }
                    input { id: "a-email", r#type: "email", autocomplete: "email", placeholder: "you@example.com", value: "{email}", oninput: move |e| email.set(e.value()) }
                }
                if mode() != "forgot" {
                    div { class: "field",
                        label { r#for: "a-pass", "Password" }
                        input { id: "a-pass", r#type: "password", autocomplete: "current-password", placeholder: "8+ characters", value: "{password}", oninput: move |e| password.set(e.value()) }
                    }
                }
                p { class: if msg().is_empty() { "form-msg" } else { "form-msg bad" }, id: "auth-msg", role: "alert", "{msg}" }
                if mode() != "forgot" {
                    label { class: "keep",
                        input { r#type: "checkbox", checked: true }
                        span { "Keep me signed in" }
                    }
                }
                button { class: "btn btn-accent wide", r#type: "button", id: "auth-submit", onclick: move |_| {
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
                }, if mode() == "signup" { "Create my M-ID" } else if mode() == "forgot" { "Send reset link" } else { "Log in" } }
                if mode() == "login" {
                    button { class: "linkish", r#type: "button", onclick: move |_| mode.set("forgot".into()), "Forgot password?" }
                }
                if mode() == "forgot" {
                    button { class: "linkish", r#type: "button", onclick: move |_| mode.set("login".into()), "Back to log in" }
                }
            }
        }
    }
}

#[component]
fn Explore() -> Element {
    let ctx = use_context::<Ctx>();
    let mut q = use_signal(String::new);
    let mut sort = use_signal(|| "visits".to_string());
    let mut cards = use_signal(Vec::<Value>::new);
    let mut note = use_signal(String::new);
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
        section { class: "explore", id: "explore",
        h1 { "Explore" }
        p { class: "lede", "Find creators by name or link, sorted by visits or likes." }
        div { class: "ex-box",
        div { class: "ex-search",
            i { class: "fa-solid fa-magnifying-glass" }
            input { placeholder: "Search", value: "{q}", oninput: move |e| q.set(e.value()) }
            button { class: "btn btn-sm", onclick: move |_| load(), "Search" }
            button { class: "btn btn-sm", onclick: move |_| { sort.set(if sort()=="visits" {"likes".into()} else {"visits".into()}); load(); }, "Sort: {sort}" }
        }
        }
        p { class: "muted", "{note}" }
        if cards().is_empty() && note().is_empty() {
            p { class: "muted", "No cards match that search." }
        }
        div { class: "explore-grid", style: "margin-top:16px",
            for card in cards() {
                Link { to: Route::Profile { slug: text(&card, "slug") }, class: "card",
                    if text(&card, "avatar").is_empty() {
                        span { class: "fm-av", "{text(&card, \"name\").chars().next().unwrap_or('M')}" }
                    } else {
                        img { src: "{text(&card, \"avatar\")}", alt: "" }
                    }
                    div {
                        h3 { "{text(&card, \"name\")}" }
                        p { class: "muted",
                            {
                                let role = text(&card, "role");
                                let city = text(&card, "city");
                                if role.is_empty() { city } else if city.is_empty() { role } else { format!("{role} · {city}") }
                            }
                        }
                        p { class: "stats", "{num(&card, \"visits\")} visits · {num(&card, \"likes\")} likes" }
                    }
                }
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
    let mut cat = use_signal(|| "all".to_string());
    let mut avatars = use_signal(|| json!({}));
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
                    let slugs = all.iter().map(|p| text(p, "slug")).filter(|s| !s.is_empty()).collect::<Vec<_>>().join(",");
                    posts.set(all);
                    note.set(String::new());
                    if !slugs.is_empty() {
                        if let Ok(av) = api.get(&format!("/api/forum/avatars?slugs={slugs}"), Some(&s)).await {
                            avatars.set(av.get("avatars").cloned().unwrap_or(json!({})));
                        }
                    }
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
    let slide_count = posts().len();
    use_effect(move || {
        let on = (ctx.session)().is_some();
        let _ = slide_count;
        if on { ctx.now.set(None); }
        spawn(async move {
            let script = if on {
                "document.body.classList.add('fm-swipe-on');document.body.dataset.page='';window.MaplePlayer&&window.MaplePlayer.pause&&window.MaplePlayer.pause();window.__midFeed&&window.__midFeed();"
            } else {
                "document.body.classList.remove('fm-swipe-on')"
            };
            let _ = document::eval(script).await;
        });
    });
    let shown: Vec<Value> = posts().into_iter().filter(|post| cat() == "all" || text(post, "cat") == cat()).collect();
    rsx! {
        if (ctx.session)().is_none() {
            section { class: "fm",
                h1 { "Feed" }
                p { class: "lede", "Log in to post, comment, and message members." }
                Link { to: Route::Login {}, class: "btn btn-accent", "Log in" }
            }
        } else {
            div { class: "fm-swipe-top",
                div { class: "fm-chips",
                    for (id, label) in [("all", "All"), ("general", "General"), ("gaming", "Gaming"), ("showcase", "Showcase"), ("help", "Help")] {
                        button { class: if cat()==id { "fm-btn on" } else { "fm-btn" }, r#type: "button", onclick: move |_| cat.set(id.to_string()), "{label}" }
                    }
                }
            }
            div { class: "fm-swipe",
                if shown.is_empty() {
                    div { class: "fm-slide-msg", if note().is_empty() { "No posts yet. Tap + to start the conversation!" } else { "{note}" } }
                }
                for post in shown {
                    {
                        let media = split_post(&post);
                        let slug = text(&post, "slug");
                        let name = text(&post, "name");
                        let initial = name.chars().next().unwrap_or('M').to_uppercase().to_string();
                        rsx! {
                            section { class: "fm-slide", "data-id": "{text(&post, \"id\")}",
                                if media.1 == "vid" && !media.2.is_empty() {
                                    video { class: "fm-slide-media", src: "{media.2}", playsinline: true, r#loop: true, preload: "metadata", muted: true }
                                    span { class: "fm-play", "❚❚" }
                                } else if (media.1 == "img" && !media.2.is_empty()) || !text(&post, "image").is_empty() {
                                    img { class: "fm-slide-media", src: if media.2.is_empty() { text(&post, "image") } else { media.2.clone() }, alt: "" }
                                }
                                div { class: "fm-slide-shade" }
                                if post.get("pinned").and_then(Value::as_bool) == Some(true) { span { class: "fm-pinned fm-slide-pin", "Pinned" } }
                                div { class: "fm-slide-info",
                                    div { class: "fm-slide-who",
                                        if avatars().get(&slug).and_then(Value::as_str).unwrap_or("").is_empty() {
                                            span { class: "fm-av", "{initial}" }
                                        } else {
                                            img { class: "fm-av", src: "{avatars().get(&slug).and_then(Value::as_str).unwrap_or(\"\")}", alt: "" }
                                        }
                                        strong { "@{slug}" }
                                        Badges { badges: post.get("badges").cloned().unwrap_or(json!({})) }
                                    }
                                    if !text(&post, "title").is_empty() { h3 { "{text(&post, \"title\")}" } }
                                    if !media.0.is_empty() { p { "{media.0}" } }
                                    div { class: "fm-meta", "{text(&post, \"cat\")}" }
                                }
                                div { class: "fm-slide-rail",
                                    button { class: if post.get("liked").and_then(Value::as_bool)==Some(true) { "fm-rail-btn on" } else { "fm-rail-btn" }, r#type: "button", aria_label: "Like", onclick: {
                                        let id = text(&post, "id");
                                        let liked = post.get("liked").and_then(Value::as_bool).unwrap_or(false);
                                        move |_| {
                                            let mut next = posts();
                                            for post in next.iter_mut() {
                                                if text(post, "id") == id {
                                                    let likes = post.get("likes").and_then(Value::as_i64).unwrap_or(0);
                                                    post["liked"] = json!(!liked);
                                                    post["likes"] = json!(if liked { (likes - 1).max(0) } else { likes + 1 });
                                                }
                                            }
                                            posts.set(next);
                                            let api = (ctx.api)();
                                            let s = (ctx.session)();
                                            let id = id.clone();
                                            spawn(async move {
                                                let path = format!("/api/forum/posts/{id}/like");
                                                let result = if liked { api.delete(&path, s.as_ref()).await } else { api.post(&path, s.as_ref(), json!({})).await };
                                                if result.is_err() { reload(); }
                                            });
                                        }
                                    }, if post.get("liked").and_then(Value::as_bool)==Some(true) { "♥ " } else { "♡ " } "{num(&post, \"likes\")}" }
                                    CommentBox { post_id: text(&post, "id") }
                                    Link { to: Route::Thread { slug: slug.clone() }, class: "fm-rail-btn", aria_label: "Message", "✉" }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

fn shop_buy_link(profile: &Value, item: &Value) -> String {
    let mut raw = text(profile, "shopWhatsApp");
    if raw.is_empty() { raw = text(profile, "contactPhone"); }
    if raw.is_empty() {
        if let Some(rows) = profile.get("channels").and_then(Value::as_array) {
            for row in rows {
                if text(row, "platform").to_lowercase().contains("whatsapp") {
                    raw = text(row, "value");
                    break;
                }
            }
        }
    }
    let msg = format!("Hi, I want to buy {}", text(item, "name")).replace(' ', "%20");
    let trimmed = raw.trim();
    if trimmed.starts_with("http://") || trimmed.starts_with("https://") {
        let join = if trimmed.contains('?') { "&" } else { "?" };
        return format!("{trimmed}{join}text={msg}");
    }
    let digits: String = trimmed.chars().filter(|c| c.is_ascii_digit()).collect();
    let target = if digits.len() >= 8 {
        digits
    } else {
        trimmed.trim_start_matches('@').trim_start_matches("wa.me/").to_string()
    };
    if target.is_empty() {
        format!("https://wa.me/?text={msg}")
    } else {
        format!("https://wa.me/{target}?text={msg}")
    }
}

fn split_post(post: &Value) -> (String, String, String) {
    let body = text(post, "body");
    for kind in ["vid", "img", "aud"] {
        let marker = format!("[[{kind}:");
        if let Some(start) = body.find(&marker) {
            let rest = &body[start + marker.len()..];
            if let Some(end) = rest.find("]]") {
                let url = rest[..end].to_string();
                let text = format!("{}{}", &body[..start], &rest[end + 2..]).trim().to_string();
                return (text, kind.to_string(), url);
            }
        }
    }
    (body, String::new(), String::new())
}

#[component]
fn CommentBox(post_id: String) -> Element {
    let mut ctx = use_context::<Ctx>();
    let mut open = use_signal(|| false);
    let mut comments = use_signal(Vec::<Value>::new);
    let mut draft = use_signal(String::new);
    let post_for_open = post_id.clone();
    rsx! {
        button { class: "fm-rail-btn", r#type: "button", aria_label: "Comments", onclick: move |_| {
            let next = !open();
            open.set(next);
            ctx.widget.set(next);
            if !next { return; }
            let api = (ctx.api)();
            let s = (ctx.session)();
            let id = post_for_open.clone();
            spawn(async move {
                if let Ok(v) = api.get(&format!("/api/forum/posts/{id}/comments"), s.as_ref()).await {
                    comments.set(v.get("comments").and_then(Value::as_array).cloned().unwrap_or_default());
                }
            });
        }, "💬" }
        if open() {
            div { class: "sheet fm-comments", onclick: move |_| { open.set(false); ctx.widget.set(false); },
                div { class: "sheet-card", onclick: move |e| e.stop_propagation(),
                    div { class: "fm-sheet-head",
                        strong { "Comments" }
                        button { class: "btn ghost", r#type: "button", onclick: move |_| { open.set(false); ctx.widget.set(false); }, "Close" }
                    }
                    if comments().is_empty() { p { class: "hint", "No comments yet. Be the first." } }
                    for c in comments() {
                        p { strong { "{text(&c, \"name\")}" } " {text(&c, \"body\")}" }
                    }
                    div { class: "row",
                        input { value: "{draft}", oninput: move |e| draft.set(e.value()), placeholder: "Add a comment" }
                        button { class: "btn btn-accent", r#type: "button", onclick: move |_| {
                            let api = (ctx.api)();
                            let s = (ctx.session)();
                            let id = post_id.clone();
                            let body = draft();
                            spawn(async move {
                                if body.trim().is_empty() { return; }
                                if api.post(&format!("/api/forum/posts/{id}/comments"), s.as_ref(), json!({"body": body})).await.is_ok() {
                                    draft.set(String::new());
                                    if let Ok(v) = api.get(&format!("/api/forum/posts/{id}/comments"), s.as_ref()).await {
                                        comments.set(v.get("comments").and_then(Value::as_array).cloned().unwrap_or_default());
                                    }
                                }
                            });
                        }, "Send" }
                    }
                }
            }
        }
    }
}

#[component]
fn Profile(slug: String) -> Element {
    let mut ctx = use_context::<Ctx>();
    let mut profile = use_signal(|| None::<Value>);
    let mut note = use_signal(String::new);
    let mut ask = use_signal(String::new);
    use_effect(move || {
        let Some(p) = profile() else { return; };
        let packed = serde_json::to_string(&p).unwrap_or_else(|_| "{}".into());
        let layout = text(&p, "layout");
        spawn(async move {
            let script = format!("(function(){{var p={packed};var n=0;function go(){{var root=document.getElementById('app');try{{if(window.MX&&window.MX.fill)window.MX.fill(root);if(window.dgFrames&&window.dgFrames.rescan)window.dgFrames.rescan();if('{layout}'==='deck'&&root&&!document.querySelector('.dk-deck')){{if(window.dgDeck)window.dgDeck(root,p,{{}});else if(n++<20)setTimeout(go,100);}}}}catch(e){{console.warn(e);}}}}go();}})()");
            let _ = document::eval(&script).await;
        });
    });
    use_effect({
        let slug = slug.clone();
        move || {
            let api = (ctx.api)();
            let slug = slug.clone();
            spawn(async move {
                match api.get(&format!("/api/profiles/{slug}"), None).await {
                    Ok(v) => {
                        if v.get("intro").and_then(Value::as_bool) != Some(false) {
                            let _ = document::eval("window.__midStarIntro && window.__midStarIntro(true)").await;
                        }
                        let packed = serde_json::to_string(&v).unwrap_or_else(|_| "{}".into());
                        let script = format!("document.body.dataset.page='card';window.MaplePlayer&&window.MaplePlayer.setProfile('card',{packed});window.MX&&window.MX.mount(document.getElementById('app'),{packed});window.MX&&window.MX.fill(document.getElementById('app'));");
                        let _ = document::eval(&script).await;
                        ctx.now.set(None);
                        let theme = text(&v, "theme");
                        if !theme.is_empty() {
                            let script = format!("document.documentElement.setAttribute('data-theme','{theme}')");
                            spawn(async move { let _ = document::eval(&script).await; });
                        }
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
            if text(&p, "layout") == "star" {
                StarCard { profile: p.clone() }
            }
            div { class: if text(&p, "layout") == "star" { "card-page star-hidden" } else if text(&p, "layout") == "builder" { "card-page canvas-page" } else { "card-page" }, "data-theme": "{text(&p, \"theme\")}", "data-cstyle": if text(&p, "cardStyle").is_empty() { "default".to_string() } else { text(&p, "cardStyle") },
            if text(&p, "layout") == "builder" {
                if p.get("blocks").and_then(Value::as_array).map(|a| a.is_empty()).unwrap_or(true) {
                    p { class: "hint", "This free canvas is empty. Open Studio and add something to it." }
                }
                BuilderView { blocks: p.get("blocks").cloned().unwrap_or(json!([])) }
            }
            div { class: "pc-left",
            article { class: "idcard", "data-theme": "{text(&p, \"theme\")}", "data-frame": "{text(&p, \"frame\")}", "data-shape": "{text(&p, \"avatarShape\")}",
                div { class: "idcard-banner",
                    if !text(&p, "banner").is_empty() { img { src: "{text(&p, \"banner\")}", alt: "" } }
                    div { class: "foil" }
                    span { class: "chip-tag",
                        if text(&p, "cardTag").is_empty() {
                            b { "ID" }
                            " / {num(&p, \"cardNo\"):03}"
                        } else {
                            "{text(&p, \"cardTag\")}"
                        }
                    }
                    span { class: if text(&p, "statusText").is_empty() { "status off" } else { "status on" },
                        i { "" }
                        if text(&p, "statusText").is_empty() { "Offline" } else { "{text(&p, \"statusText\")}" }
                    }
                }
                div { class: "idcard-body",
                    div { class: "idcard-head",
                        if p.get("showVisits").and_then(Value::as_bool) != Some(false) {
                            span { class: "visits", title: "Visits",
                                i { class: "fa-solid fa-eye" }
                                span { "data-visits": "", "{num(&p, \"visits\")}" }
                            }
                        }
                        div { class: "avatar", "data-adeco": "{text(&p, \"avatarDeco\")}",
                            div { class: "avatar-inner",
                                if text(&p, "avatar").is_empty() { span { "{text(&p, \"name\").chars().next().unwrap_or('M')}" } } else { img { src: "{text(&p, \"avatar\")}", alt: "" } }
                            }
                        }
                        div { class: "who",
                            h1 { "{text(&p, \"name\")}"
                                Badges { badges: p.get("badges").cloned().unwrap_or(json!({})) }
                            }
                            if !text(&p, "role").is_empty() { p { "{text(&p, \"role\")}" } }
                        }
                        button { class: "like", "data-act": "like", r#type: "button", aria_label: "Like this card", onclick: {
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
                        },
                            i { class: "fa-solid fa-heart" }
                            span { "{num(&p, \"likes\")}" }
                        }
                    }
                    if !text(&p, "bio").is_empty() { p { class: "bio", "{text(&p, \"bio\")}" } }
                    dl { class: "facts",
                        div { dt { "Based in" } dd { if text(&p, "city").is_empty() { "—" } else { "{text(&p, \"city\")}" } } }
                        div { dt { "Their time" } dd { class: "mono", "data-clock": "", if text(&p, "timezone").is_empty() { "—" } else { "{text(&p, \"timezone\").replace('_', \" \")}" } } }
                    }
                    div { class: "mrz", "aria-hidden": "true",
                        span { "MAPLE ID {slug}" }
                        span { "{slug}" }
                    }
                }
            }
            div { class: "actions",
                button { class: "btn btn-accent grow", r#type: "button", onclick: {
                    let slug = slug.clone();
                    let name = text(&p, "name");
                    move |_| {
                        copy_value(format!("https://www.m-id.site/{slug}"));
                        flash(ctx.toast, format!("{name} link copied"));
                    }
                }, i { class: "fa-solid fa-address-card" } " Save contact" }
                button { class: "btn icon", r#type: "button", aria_label: "Copy link", onclick: {
                    let slug = slug.clone();
                    move |_| {
                        copy_value(format!("https://www.m-id.site/{slug}"));
                        flash(ctx.toast, "Link copied");
                    }
                }, i { class: "fa-solid fa-link" } }
                button { class: "btn icon", r#type: "button", aria_label: "Share", onclick: {
                    let slug = slug.clone();
                    move |_| {
                        copy_value(format!("https://www.m-id.site/{slug}"));
                        flash(ctx.toast, "Link copied");
                    }
                }, i { class: "fa-solid fa-share-nodes" } }
                button { class: "btn icon", r#type: "button", aria_label: "Play music", onclick: {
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
                }, i { class: "fa-solid fa-play" } }
            }
            div { class: "reactions",
                for reaction in ["🔥", "💜", "😂", "👏"] {
                    button { r#type: "button", onclick: {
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
                Link { to: Route::Thread { slug: slug.clone() }, class: "btn", "Message" }
            }
            if (ctx.me)().and_then(|me| me.get("slug").and_then(Value::as_str).map(|s| s == slug)).unwrap_or(false) {
                Link { to: Route::Studio {}, class: "owner-bar",
                    i { class: "fa-solid fa-pen" }
                    " This is your card — edit in Studio"
                }
            }
            }
                if text(&p, "layout") != "star" {
                LinkSection { title: "Games", rows: p.get("gaming").cloned().unwrap_or(json!([])) }
                LinkSection { title: "Socials & channels", rows: p.get("channels").cloned().unwrap_or(json!([])) }
                if p.get("musicOn").and_then(Value::as_bool) != Some(false) {
                    Collection { title: if text(&p,"musicTitle").is_empty() {"Music I like".into()} else { text(&p,"musicTitle") }, items: p.get("musicLikes").cloned().unwrap_or(json!([])), profile: p.clone() }
                }
                if p.get("animeOn").and_then(Value::as_bool) != Some(false) {
                    Collection { title: if text(&p,"animeTitle").is_empty() {"Anime".into()} else { text(&p,"animeTitle") }, items: p.get("anime").cloned().unwrap_or(json!([])), profile: p.clone() }
                }
                if !text(&p, "donate").is_empty() || !text(&p, "sociabuzz").is_empty() {
                    section { class: "widget-section",
                        a { class: "btn btn-accent donate-btn", href: support_link(&p), target: "_blank", rel: "noopener noreferrer",
                            i { class: "fa-solid fa-heart" }
                            if text(&p, "donateLabel").is_empty() { " Give Support" } else { " {text(&p, \"donateLabel\")}" }
                        }
                    }
                }
                if p.get("shopEnabled").and_then(Value::as_bool)==Some(true) {
                    section { class: "list shop",
                        h2 { span { if text(&p,"shopTitle").is_empty() { "Shop" } else { "{text(&p, \"shopTitle\")}" } } }
                        p { class: "muted", "{text(&p, \"shopNote\")}" }
                        ul {
                            for item in p.get("products").and_then(Value::as_array).cloned().unwrap_or_default() {
                                li { class: "shop-item",
                                    span { class: "shop-txt",
                                        b { "{text(&item, \"name\")}" }
                                        span { class: "shop-price", "{item.get(\"price\").and_then(Value::as_f64).unwrap_or(0.0)}" }
                                    }
                                    a { class: "btn btn-sm shop-buy", href: shop_buy_link(&p, &item), "data-pay": pay_attr(&p, &item), target: "_blank", rel: "noopener noreferrer",
                                        i { class: "fa-brands fa-whatsapp" }
                                        " Buy"
                                    }
                                }
                            }
                        }
                    }
                }
                section { class: "list note-box",
                    h2 { span { "Leave a note" } }
                    textarea { placeholder: "Anonymous message", value: "{ask}", oninput: move |e| ask.set(e.value()) }
                    button { class: "btn btn-accent", onclick: {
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
}

#[component]
fn LinkSection(title: String, rows: Value) -> Element {
    let ctx = use_context::<Ctx>();
    let list = rows.as_array().cloned().unwrap_or_default();
    if list.is_empty() { return rsx! {}; }
    rsx! {
        section { class: "list",
            h2 { span { "{title}" } }
            ul {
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
fn StarCard(profile: Value) -> Element {
    let packed = serde_json::to_string(&profile).unwrap_or_else(|_| "{}".into());
    use_effect(move || {
        let packed = packed.clone();
        spawn(async move {
            let script = format!("(function(){{var f=document.getElementById('star-card'); if(!f) return; var p={packed}; var go=function(){{ try{{ f.contentWindow.renderCard(p); }}catch(e){{}} }}; f.addEventListener('load', go); if(f.contentWindow && f.contentWindow.renderCard) go(); }})()");
            let _ = document::eval(&script).await;
        });
    });
    rsx! {
        iframe { id: "star-card", class: "star-frame", title: "Card", src: "/owner/index.html?embed=1" }
    }
}

fn support_link(profile: &Value) -> String {
    let donate = text(profile, "donate");
    if !donate.is_empty() { return donate; }
    let user = text(profile, "sociabuzz");
    if user.is_empty() { String::new() } else { format!("https://sociabuzz.com/{user}/donate") }
}

fn pay_attr(profile: &Value, item: &Value) -> String {
    if profile.get("payEnabled").and_then(Value::as_bool) != Some(true) { return String::new(); }
    let qr = text(profile, "payQr");
    if qr.is_empty() { return String::new(); }
    json!({
        "qr": qr,
        "fg": text(profile, "payFg"),
        "bg": text(profile, "payBg"),
        "dots": if text(profile, "payDots").is_empty() { "rounded".to_string() } else { text(profile, "payDots") },
        "icon": if text(profile, "payIcon").is_empty() { "star".to_string() } else { text(profile, "payIcon") },
        "amount": profile.get("payAmount").and_then(Value::as_bool)==Some(true),
        "seller": text(profile, "name"),
        "slug": text(profile, "slug"),
        "item": text(item, "name"),
        "price": item.get("price").and_then(Value::as_f64).unwrap_or(0.0),
        "text": format!("{}", item.get("price").and_then(Value::as_f64).unwrap_or(0.0)),
        "wa": shop_buy_link(profile, item),
    }).to_string()
}

#[component]
fn Collection(title: String, items: Value, profile: Value) -> Element {
    let _profile = profile;
    let list = items.as_array().cloned().unwrap_or_default();
    if list.is_empty() { return rsx! {}; }
    let anime = list.iter().any(|item| !text(item, "status").is_empty() || item.get("score").is_some());
    let count = list.len();
    rsx! {
        section { class: if anime { "mx-sec mx-anime-sec" } else { "mx-sec mx-music" },
            header { class: "mx-head",
                h2 {
                    i { class: if anime { "fa-solid fa-tv" } else { "fa-solid fa-compact-disc" } }
                    " {title}"
                }
                span { if anime { "{count} titles" } else { "{count} songs" } }
            }
            div { class: "mx-rail",
                ul { class: "mx-track",
                    for (i, item) in list.into_iter().enumerate() {
                        {
                            let title_text = text(&item, "title");
                            let sub = {
                                let artist = text(&item, "artist");
                                let status = text(&item, "status");
                                if !artist.is_empty() { artist } else { status }
                            };
                            let cover = {
                                let art = text(&item, "art");
                                let image = text(&item, "image");
                                let cover = text(&item, "cover");
                                if !art.is_empty() { art } else if !image.is_empty() { image } else { cover }
                            };
                            let initial = title_text.chars().next().unwrap_or('M').to_string();
                            rsx! {
                                if anime {
                                    li { class: "mx-anime", style: "--i:{i}",
                                        article {
                                            div { class: "mx-cover",
                                                if cover.is_empty() { span { class: "mx-art-ph", "{initial}" } } else { img { src: "{cover}", alt: "" } }
                                            }
                                            strong { "{title_text}" }
                                            span { "{sub}" }
                                        }
                                    }
                                } else {
                                    li { class: "mx-song", style: "--i:{i}",
                                        button { class: "mx-song-btn", r#type: "button", "data-mx-play": "{i}", onclick: {
                                            let item = item.clone();
                                            move |_| {
                                                let packed = serde_json::to_string(&item).unwrap_or_else(|_| "{}".into());
                                                spawn(async move {
                                                    let script = format!("(function(){{var item={packed};var track={{url:item.url||'',audio:item.audio||'',title:item.title||'',artist:item.artist||'',art:item.art||item.cover||''}};if(window.MaplePlayer&&window.MaplePlayer.play)window.MaplePlayer.play(track);}})()");
                                                    let _ = document::eval(&script).await;
                                                });
                                            }
                                        },
                                            span { class: "mx-art", "data-fill-url": if cover.is_empty() { text(&item, "url") } else { String::new() },
                                                span { class: "mx-art-ph", "{initial}" }
                                                if !cover.is_empty() { img { src: "{cover}", alt: "" } }
                                                span { class: "mx-play", i { class: "fa-solid fa-play" } }
                                            }
                                            span { class: "mx-t", "{title_text}" }
                                            span { class: "mx-a", "{sub}" }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

#[component]
fn StudioPreview(profile: Value, layout: String, style: String) -> Element {
    let d = profile;
    rsx! {
        div { class: "preview-inner", "data-theme": "{text(&d, \"theme\")}", "data-cstyle": "{style}",
            div { class: if layout == "builder" { "card-page canvas-page" } else { "card-page" },
                if layout == "builder" {
                    BuilderView { blocks: d.get("blocks").cloned().unwrap_or(json!([])) }
                }
                article { class: "idcard", "data-theme": "{text(&d, \"theme\")}", "data-frame": "{text(&d, \"frame\")}",
                    div { class: "idcard-banner",
                        if !text(&d, "banner").is_empty() { img { src: "{text(&d, \"banner\")}", alt: "" } }
                        div { class: "foil" }
                    }
                    div { class: "idcard-body",
                        div { class: "idcard-head",
                            span { class: "visits", title: "Visits",
                                i { class: "fa-solid fa-eye" }
                                span { "data-visits": "", "{num(&d, \"visits\")}" }
                            }
                            div { class: "avatar",
                                div { class: "avatar-inner",
                                    if text(&d, "avatar").is_empty() { span { "{text(&d, \"name\").chars().next().unwrap_or('M')}" } } else { img { src: "{text(&d, \"avatar\")}", alt: "" } }
                                }
                            }
                            div { class: "who",
                                h1 { "{text(&d, \"name\")}" }
                                p { "{text(&d, \"role\")}" }
                            }
                            button { class: "like", "data-act": "like", r#type: "button", aria_label: "Like this card",
                                i { class: "fa-solid fa-heart" }
                                span { "{num(&d, \"likes\")}" }
                            }
                        }
                        p { class: "bio", "{text(&d, \"bio\")}" }
                        dl { class: "facts",
                            div { dt { "Based in" } dd { "{text(&d, \"city\")}" } }
                            div { dt { "Their time" } dd { class: "mono", "data-clock": "", if text(&d, "timezone").is_empty() { "—" } else { "{text(&d, \"timezone\").replace('_', \" \")}" } } }
                        }
                    }
                }
                div { class: "actions",
                    button { class: "btn btn-accent grow", r#type: "button", "Save contact" }
                    button { class: "btn icon", r#type: "button", aria_label: "Copy link", i { class: "fa-solid fa-link" } }
                    button { class: "btn icon", r#type: "button", aria_label: "Share", i { class: "fa-solid fa-share-nodes" } }
                    button { class: "btn icon", r#type: "button", aria_label: "Play music", i { class: "fa-solid fa-play" } }
                }
                div { class: "reactions",
                    button { r#type: "button", "🔥" }
                    button { r#type: "button", "💜" }
                    button { r#type: "button", "😂" }
                    button { r#type: "button", "👏" }
                }
                if d.get("musicOn").and_then(Value::as_bool) != Some(false) {
                    Collection { title: if text(&d,"musicTitle").is_empty() {"Music I like".into()} else { text(&d,"musicTitle") }, items: d.get("musicLikes").cloned().unwrap_or(json!([])), profile: d.clone() }
                }
                if d.get("animeOn").and_then(Value::as_bool) != Some(false) {
                    Collection { title: if text(&d,"animeTitle").is_empty() {"Anime".into()} else { text(&d,"animeTitle") }, items: d.get("anime").cloned().unwrap_or(json!([])), profile: d.clone() }
                }
            }
        }
    }
}

#[component]
fn BuilderView(blocks: Value) -> Element {
    rsx! {
        div { class: "canvas",
            for b in blocks.as_array().cloned().unwrap_or_default() {
                div { class: "block", style: "left:{num(&b,\"x\")}px;top:{num(&b,\"y\")}px;width:{num(&b,\"w\")}px;height:{num(&b,\"h\")}px;color:{text(&b,\"c\")};font-size:{num(&b,\"fs\")}px",
                    if text(&b, "t") == "img" && !text(&b, "src").is_empty() {
                        img { src: "{text(&b, \"src\")}", alt: "" }
                    } else {
                        "{text(&b, \"txt\")}"
                    }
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
        div { class: "mpx-mini in", id: "mp-mini", role: "region", aria_label: "Music player",
            div { class: "mpx-hit",
                span { class: "mpx-art", i { class: "fa-solid fa-music", "aria-hidden": "true" } }
                span { class: "mpx-meta",
                    b { class: "mpx-title", if text(&track,"title").is_empty() { "Now playing" } else { "{text(&track, \"title\")}" } }
                    small { class: "mpx-artist", "{text(&track, \"artist\")}" }
                }
            }
            if !audio.is_empty() {
                audio { class: "mpx-audio", controls: true, autoplay: true, src: "{audio}" }
            } else if !yt.is_empty() {
                iframe { class: "mpx-yt", src: "https://www.youtube.com/embed/{yt}?autoplay=1", title: "Featured track", allow: "autoplay; encrypted-media" }
            } else if !url.is_empty() {
                a { class: "btn ghost", href: "{url}", target: "_blank", "Open track" }
            }
            Lyrics { title: text(&track, "title"), artist: text(&track, "artist") }
            button { class: "mpx-ex", r#type: "button", aria_label: "Close player", onclick: move |_| ctx.now.set(None), "✕" }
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
    let mut tab = use_signal(|| "profile".to_string());
    let mut view = use_signal(|| "edit".to_string());
    let mut hydrated = use_signal(|| false);
    let mut qr_open = use_signal(|| false);
    use_effect(move || {
        ctx.widget.set(qr_open());
        if !qr_open() { return; }
        let slug = text(&draft(), "slug");
        spawn(async move {
            let url = format!("https://m-id.site/{slug}");
            let script = format!("(async function(){{var box=document.querySelector('.studio-qr'); if(!box||!window.dgQRLib) return ''; var svg=await window.dgQRLib.toString({}, {{margin:1,width:220}}); box.innerHTML=svg; return svg;}})()", serde_json::to_string(&url).unwrap_or_else(|_| "\"\"".into()));
            let _ = document::eval(&script).await;
        });
    });
    use_effect(move || {
        if hydrated() { return; }
        if let Some(p) = (ctx.me)() {
            draft.set(p);
            hydrated.set(true);
        }
    });
    use_effect(move || {
        let d = draft();
        let layout = {
            let s = text(&d, "layout");
            if s.is_empty() { "basic".to_string() } else { s }
        };
        let packed = serde_json::to_string(&d).unwrap_or_else(|_| "{}".into());
        let _open = view();
        spawn(async move {
            let script = format!("(function(){{var p={packed};var n=0;function go(){{var root=document.getElementById('preview');try{{if(window.dgFrames&&window.dgFrames.rescan)window.dgFrames.rescan();if('{layout}'==='deck'&&root&&!root.querySelector('.dk-deck')&&root.querySelector('.idcard')){{if(window.dgDeck)window.dgDeck(root,p,{{preview:true}});else if(n++<30)setTimeout(go,80);}}}}catch(e){{console.warn(e);}}}}setTimeout(go,80);}})()");
            let _ = document::eval(&script).await;
        });
    });
    let shop_tab = tab() == "shop";
    use_effect(move || {
        if !shop_tab { return; }
        spawn(async move {
            let _ = document::eval("window.MaplePay&&document.querySelector('[data-pay-editor]')&&window.MaplePay.mountEditor(document.querySelector('[data-pay-editor]'))").await;
        });
    });
    if (ctx.session)().is_none() {
        return rsx! {
            div { class: "notfound",
                p { class: "eyebrow", "Studio" }
                h1 { "Log in to edit your " em { "ID" } }
                p { class: "lede", "Upload your profile picture and banner, then publish your card." }
                Link { to: Route::Login {}, class: "btn btn-accent", "Log in or sign up" }
            }
        };
    }
    let d = draft();
    let layout = {
        let s = text(&d, "layout");
        if s.is_empty() { "basic".to_string() } else { s }
    };
    let style = {
        let s = text(&d, "cardStyle");
        if s.is_empty() { "default".to_string() } else { s }
    };
    let star = layout == "star";
    let dirty = hydrated() && (ctx.me)().as_ref() != Some(&d);
    let slug = text(&d, "slug");
    let email = (ctx.session)().map(|s| s.email).unwrap_or_default();
    let signed_as = if email.is_empty() { "Signed in".to_string() } else { format!("Signed in as {email}") };
    let themes = [
        ("maple", "Maple"), ("flame", "Flame"), ("cyber", "Cyber"), ("emerald", "Emerald"), ("sakura", "Sakura"),
        ("autumn", "Autumn"), ("sunset", "Sunset"), ("crimson", "Crimson"), ("gold", "Gold"), ("forest", "Forest"),
        ("ocean", "Ocean"), ("mono", "Mono"), ("midnight", "Midnight"), ("ice", "Ice"), ("matcha", "Matcha"),
        ("rose", "Rose"), ("lava", "Lava"), ("mint", "Mint"), ("sand", "Sand"), ("lime", "Lime"), ("sky", "Sky"),
        ("neon", "Neon"), ("coral", "Coral"), ("toxic", "Toxic"), ("ruby", "Ruby"), ("sapphire", "Sapphire"),
        ("amber", "Amber"), ("storm", "Storm"), ("bubblegum", "Bubblegum"), ("cocoa", "Cocoa"), ("retro", "Retro"),
        ("tropical", "Tropical"),
    ];
    rsx! {
        div { class: "studio studio-enter", "data-view": "{view}",
            div { class: "linkbar",
                div { class: "linkbar-url",
                    span { class: "eyebrow", "Your unique link" }
                    a { href: "/{slug}", "m-id.site/" b { "{slug}" } }
                }
                div { class: "linkbar-actions",
                    button { class: "btn btn-sm", r#type: "button", onclick: {
                        let slug = slug.clone();
                        move |_| {
                            let slug = slug.clone();
                            spawn(async move {
                                let url = format!("{}/{slug}", "https://m-id.site");
                                let script = format!("navigator.clipboard.writeText({})", serde_json::to_string(&url).unwrap_or_else(|_| "\"\"".into()));
                                let _ = document::eval(&script).await;
                                flash(ctx.toast, "Link copied");
                            });
                        }
                    }, i { class: "fa-solid fa-link" } " Copy" }
                    button { class: "btn btn-sm", r#type: "button", onclick: move |_| qr_open.set(true), i { class: "fa-solid fa-qrcode" } " QR" }
                    Link { to: Route::Profile { slug: slug.clone() }, class: "btn btn-sm", i { class: "fa-solid fa-eye" } " View" }
                }
            }
            div { class: "st-switch", role: "tablist",
                button { class: if view()=="edit" { "on" } else { "" }, r#type: "button", role: "tab", onclick: move |_| { view.set("edit".into()); ctx.widget.set(false); }, i { class: "fa-solid fa-pen" } " Edit" }
                button { class: if view()=="preview" { "on" } else { "" }, r#type: "button", role: "tab", onclick: move |_| { view.set("preview".into()); ctx.widget.set(true); }, i { class: "fa-solid fa-mobile-screen" } " Preview" }
            }
            div { class: "studio-grid",
                form { id: "editor", class: "editor", onsubmit: move |e| e.prevent_default(),
                    nav { class: "tabs", role: "tablist", aria_label: "Editor sections",
                        button { class: if tab()=="profile" { "tab active" } else { "tab" }, r#type: "button", role: "tab", "data-tab": "profile", onclick: move |_| tab.set("profile".into()), i { class: "fa-regular fa-user" } " Profile" }
                        button { class: if tab()=="links" { "tab active" } else { "tab" }, r#type: "button", role: "tab", "data-tab": "links", onclick: move |_| tab.set("links".into()), i { class: "fa-solid fa-link" } " Links" }
                        button { class: if tab()=="look" { "tab active" } else { "tab" }, r#type: "button", role: "tab", "data-tab": "look", onclick: move |_| tab.set("look".into()), i { class: "fa-solid fa-palette" } " Look" }
                        button { class: if tab()=="extras" { "tab active" } else { "tab" }, r#type: "button", role: "tab", "data-tab": "extras", onclick: move |_| tab.set("extras".into()), i { class: "fa-solid fa-wand-magic-sparkles" } " Extras" }
                        button { class: if tab()=="shop" { "tab active" } else { "tab" }, r#type: "button", role: "tab", "data-tab": "shop", onclick: move |_| tab.set("shop".into()), i { class: "fa-solid fa-bag-shopping" } " Shop & support" }
                        button { class: if tab()=="media" { "tab active" } else { "tab" }, r#type: "button", role: "tab", "data-tab": "media", onclick: move |_| tab.set("media".into()), i { class: "fa-solid fa-compact-disc" } " Music & anime" }
                    }

                    div { class: "tab-panel", hidden: tab()!="profile",
                        fieldset {
                            legend { "Identity" }
                            Field { label: "Display name", value: text(&d, "name"), onchange: move |v| set_field(&mut draft, "name", v) }
                            Field { label: "Tagline", value: text(&d, "role"), onchange: move |v| set_field(&mut draft, "role", v) }
                            div { class: "field",
                                label { "Bio " small { "{text(&d, \"bio\").chars().count()}/280" } }
                                textarea { rows: "3", maxlength: "280", placeholder: "A line or two about you", value: "{text(&d, \"bio\")}", oninput: move |e| set_field(&mut draft, "bio", e.value()) }
                            }
                            div { class: "two",
                                Field { label: "Country", value: text(&d, "country"), onchange: move |v| set_field(&mut draft, "country", v) }
                                Field { label: "City", value: text(&d, "city"), onchange: move |v| set_field(&mut draft, "city", v) }
                            }
                        }
                        fieldset {
                            legend { "Photos" }
                            div { class: "field media-field",
                                label { "Profile picture" }
                                label { class: "media-drop", r#for: "avatar-file",
                                    i { class: "fa-solid fa-cloud-arrow-up", "aria-hidden": "true" }
                                    strong { "Drop an image or choose a file" }
                                    span { "JPG, PNG, GIF or WebP · up to 3 MB" }
                                    input { id: "avatar-file", class: "media-file", r#type: "file", "data-photo": "avatar", accept: "image/jpeg,image/png,image/gif,image/webp", onchange: move |_| {
                                        let token = (ctx.session)().map(|s| s.access_token).unwrap_or_default();
                                        spawn(async move {
                                            let script = format!("(async function(){{var i=document.querySelector('#editor input[data-photo=avatar]');var f=i&&i.files&&i.files[0];if(!f)return '';return await window.__midUpload(f, {}, 'img');}})()", serde_json::to_string(&token).unwrap_or_else(|_| "\"\"".into()));
                                            if let Ok(v) = document::eval(&script).await {
                                                let url = v.as_str().unwrap_or("").to_string();
                                                if !url.is_empty() { set_field(&mut draft, "avatar", url); }
                                            }
                                        });
                                    } }
                                }
                                label { r#for: "avatar-url", "Or paste an image URL" }
                                input { id: "avatar-url", r#type: "url", placeholder: "https://…/me.jpg", value: "{text(&d, \"avatar\")}", oninput: move |e| set_field(&mut draft, "avatar", e.value()) }
                            }
                            div { class: "field media-field",
                                label { "Banner" }
                                label { class: "media-drop", r#for: "banner-file",
                                    i { class: "fa-solid fa-cloud-arrow-up", "aria-hidden": "true" }
                                    strong { "Drop an image or choose a file" }
                                    span { "JPG, PNG, GIF or WebP · up to 3 MB" }
                                    input { id: "banner-file", class: "media-file", r#type: "file", "data-photo": "banner", accept: "image/jpeg,image/png,image/gif,image/webp", onchange: move |_| {
                                        let token = (ctx.session)().map(|s| s.access_token).unwrap_or_default();
                                        spawn(async move {
                                            let script = format!("(async function(){{var i=document.querySelector('#editor input[data-photo=banner]');var f=i&&i.files&&i.files[0];if(!f)return '';return await window.__midUpload(f, {}, 'img');}})()", serde_json::to_string(&token).unwrap_or_else(|_| "\"\"".into()));
                                            if let Ok(v) = document::eval(&script).await {
                                                let url = v.as_str().unwrap_or("").to_string();
                                                if !url.is_empty() { set_field(&mut draft, "banner", url); }
                                            }
                                        });
                                    } }
                                }
                                label { r#for: "banner-url", "Or paste an image or video URL" }
                                input { id: "banner-url", r#type: "url", placeholder: "https://…/banner.mp4", value: "{text(&d, \"banner\")}", oninput: move |e| set_field(&mut draft, "banner", e.value()) }
                            }
                        }
                        fieldset {
                            legend { "Contact " small { "optional" } }
                            div { class: "two",
                                div { class: "field", label { "Phone" } input { r#type: "tel", maxlength: "30", placeholder: "+60 12-345 6789", value: "{text(&d, \"contactPhone\")}", oninput: move |e| set_field(&mut draft, "contactPhone", e.value()) } }
                                div { class: "field", label { "Email" } input { r#type: "email", maxlength: "190", placeholder: "you@example.com", value: "{text(&d, \"contactEmail\")}", oninput: move |e| set_field(&mut draft, "contactEmail", e.value()) } }
                            }
                            p { class: "hint", "Added to the file people download with “Save contact” (Star layout). Anyone who opens your card can see it, so leave these empty to keep them private." }
                        }
                        fieldset {
                            legend { "Community" }
                            label { class: "toggle",
                                input { r#type: "checkbox", checked: d.get("listed").and_then(Value::as_bool) != Some(false), onchange: move |e| set_value(&mut draft, "listed", json!(e.checked())) }
                                span {}
                                " Show my card in the creator list on the homepage"
                            }
                            p { class: "hint", "People can find you by name or link and you can appear on the Most visited / Most loved list. Your card always stays open by its link." }
                        }
                        fieldset {
                            legend { "Online hours" }
                            div { class: "two",
                                div { class: "field", label { "From" } input { r#type: "time", value: "{text(&d, \"openTime\")}", oninput: move |e| set_field(&mut draft, "openTime", e.value()) } }
                                div { class: "field", label { "Until" } input { r#type: "time", value: "{text(&d, \"closeTime\")}", oninput: move |e| set_field(&mut draft, "closeTime", e.value()) } }
                            }
                            p { class: "hint", "Visitors see Online / Offline based on your time zone. Late-night ranges like 20:00–02:00 work. Same start and end = always online." }
                        }
                    }

                    div { class: "tab-panel", hidden: tab()!="links",
                        p { class: "hint panel-hint", "Add your socials and game IDs. Anything starting with https:// opens as a link." }
                        fieldset {
                            legend { "Socials & channels" }
                            PairList { label: "Socials", rows: d.get("channels").cloned().unwrap_or(json!([])), onchange: move |v| set_value(&mut draft, "channels", v) }
                        }
                        fieldset {
                            legend { "Game IDs" }
                            label { class: "toggle",
                                input { r#type: "checkbox", checked: d.get("openGame").and_then(Value::as_bool) != Some(false), onchange: move |e| set_value(&mut draft, "openGame", json!(e.checked())) }
                                span {}
                                " Open the game after someone copies an ID (phones only)"
                            }
                            p { class: "hint", "Roblox and Minecraft open straight away. For other games the store page opens, where one tap on Open starts the game." }
                            PairList { label: "Games", rows: d.get("gaming").cloned().unwrap_or(json!([])), onchange: move |v| set_value(&mut draft, "gaming", v) }
                        }
                    }

                    div { class: "tab-panel", hidden: tab()!="look",
                        fieldset {
                            legend { "Card layout" }
                            div { class: "layout-pick",
                                label { class: "layout-opt",
                                    input { r#type: "radio", name: "layout", checked: layout=="basic", onchange: move |_| set_field(&mut draft, "layout", "basic".into()) }
                                    span { b { "Basic" } small { "Clean and simple card" } }
                                }
                                label { class: "layout-opt",
                                    input { r#type: "radio", name: "layout", checked: layout=="deck", onchange: move |_| set_field(&mut draft, "layout", "deck".into()) }
                                    span { b { "Glass slides" } small { "One section on screen at a time, with a dot slider" } }
                                }
                                label { class: "layout-opt",
                                    input { r#type: "radio", name: "layout", checked: layout=="star", onchange: move |_| set_field(&mut draft, "layout", "star".into()) }
                                    span { b { "Star" } small { "Star intro, gear list, sounds and lots of options" } }
                                }
                                label { class: "layout-opt",
                                    input { r#type: "radio", name: "layout", checked: layout=="builder", onchange: move |_| set_field(&mut draft, "layout", "builder".into()) }
                                    span { b { "Free canvas" } small { "Drag and drop text, photos, buttons and shapes" } }
                                }
                            }
                            p { class: "hint", "You can switch any time. The preview updates with your card." }
                        }
                        fieldset {
                            legend { "Card frame" }
                            p { class: "hint", "A living frame around your card. Pick one and watch the preview." }
                            div { class: "layout-pick",
                                button { class: if text(&d, "frame").is_empty() { "btn btn-accent" } else { "btn" }, r#type: "button", onclick: move |_| set_field(&mut draft, "frame", String::new()), "None" }
                                for id in ["dragon", "phoenix", "celestial", "tech", "cyber", "reactor", "neon", "kitty", "cloudkitty", "starbunny", "mooncat", "garden"] {
                                    button { class: if text(&d, "frame")==id { "btn btn-accent" } else { "btn" }, r#type: "button", onclick: move |_| set_field(&mut draft, "frame", id.to_string()), "{id}" }
                                }
                            }
                        }
                        fieldset { hidden: layout!="deck",
                            legend { "Glass slides background" }
                            p { class: "hint", "Keep the theme background, use your banner, or paste a picture, GIF, or video URL." }
                            Field { label: "Background", value: if text(&d, "deckBg").is_empty() { "theme".to_string() } else { text(&d, "deckBg") }, onchange: move |v| set_field(&mut draft, "deckBg", v) }
                            Field { label: "Picture, GIF, or video URL", value: text(&d, "deckBgUrl"), onchange: move |v| set_field(&mut draft, "deckBgUrl", v) }
                        }
                        fieldset { hidden: layout!="builder",
                            legend { "Free canvas" }
                            p { class: "hint", "Build your card like a blank page. Add text here, or open the builder for photos, buttons, and shapes." }
                            CanvasBits { blocks: d.get("blocks").cloned().unwrap_or(json!([])), onchange: move |v| set_value(&mut draft, "blocks", v) }
                            Link { to: Route::Builder {}, class: "btn btn-accent", i { class: "fa-solid fa-wand-magic-sparkles" } " Open page builder" }
                        }
                        fieldset {
                            legend { "Theme" }
                            div { class: "field",
                                label { "Theme" }
                                div { class: "swatches",
                                    for (id, label) in themes {
                                        label { class: "swatch", "data-theme": "{id}",
                                            input { r#type: "radio", name: "theme", checked: text(&d, "theme")==id || (id=="flame" && text(&d, "theme").is_empty()), onchange: move |_| {
                                                set_field(&mut draft, "theme", id.to_string());
                                                spawn(async move {
                                                    let _ = document::eval(&format!("document.documentElement.setAttribute('data-theme','{id}')")).await;
                                                });
                                            } }
                                            span {}
                                            "{label}"
                                        }
                                    }
                                }
                            }
                            label { class: "toggle",
                                input { r#type: "checkbox", checked: d.get("bgFx").and_then(Value::as_bool) != Some(false), onchange: move |e| set_value(&mut draft, "bgFx", json!(e.checked())) }
                                span {}
                                " Animated theme background"
                            }
                            p { class: "hint", "Each theme has its own moving background and big shape behind the card." }
                            div { class: "field",
                                label { "Card style" }
                                div { class: "swatches",
                                    for (id, label) in [("default", "Default"), ("outline", "Outline"), ("solid", "Solid"), ("neon", "Neon"), ("bubble", "Bubble"), ("tinted", "Tinted")] {
                                        label { class: "swatch",
                                            input { r#type: "radio", name: "cardStyle", checked: style==id, onchange: move |_| set_field(&mut draft, "cardStyle", id.to_string()) }
                                            span {}
                                            "{label}"
                                        }
                                    }
                                }
                            }
                            label { class: "toggle",
                                input { r#type: "checkbox", checked: d.get("liquidGlass").and_then(Value::as_bool) == Some(true), onchange: move |e| set_value(&mut draft, "liquidGlass", json!(e.checked())) }
                                span {}
                                " Clear glass look"
                            }
                            p { class: "hint", "Soft see-through panels, clean like the home page. Off by default." }
                            div { class: "field frost",
                                label { "Frost " small { "how frosted the glass is (0 = clear, 40 = very frosted)" } }
                                div { class: "frost-row",
                                    input { r#type: "range", min: "0", max: "40", step: "1", value: "{d.get(\"glassBlur\").and_then(Value::as_i64).unwrap_or(14)}", oninput: move |e| set_value(&mut draft, "glassBlur", json!(e.value().parse::<i64>().unwrap_or(14))) }
                                    output { "{d.get(\"glassBlur\").and_then(Value::as_i64).unwrap_or(14)}" }
                                }
                            }
                        }
                        fieldset { hidden: !star,
                            legend { "Star look" }
                            div { class: "two",
                                div { class: "field", label { "Main colour" } input { r#type: "color", value: if text(&d, "accent").is_empty() { "#ff6a3d".to_string() } else { text(&d, "accent") }, oninput: move |e| set_field(&mut draft, "accent", e.value()) } }
                                div { class: "field", label { "Glow colour" } input { r#type: "color", value: if text(&d, "accent2").is_empty() { "#ffb067".to_string() } else { text(&d, "accent2") }, oninput: move |e| set_field(&mut draft, "accent2", e.value()) } }
                            }
                            Field { label: "Card tag", value: text(&d, "cardTag"), onchange: move |v| set_field(&mut draft, "cardTag", v) }
                            Field { label: "Status line", value: text(&d, "statusText"), onchange: move |v| set_field(&mut draft, "statusText", v) }
                            div { class: "field",
                                label { "Online badge" }
                                select { value: if text(&d, "statusMode").is_empty() { "auto".to_string() } else { text(&d, "statusMode") }, onchange: move |e| set_field(&mut draft, "statusMode", e.value()),
                                    option { value: "auto", "Automatic (from my online hours)" }
                                    option { value: "online", "Always online" }
                                    option { value: "offline", "Always offline" }
                                    option { value: "hidden", "Hide it" }
                                }
                            }
                            Field { label: "Footer text", value: text(&d, "footerText"), onchange: move |v| set_field(&mut draft, "footerText", v) }
                            div { class: "field",
                                label { "Profile picture shape" }
                                select { value: if text(&d, "avatarShape").is_empty() { "circle".to_string() } else { text(&d, "avatarShape") }, onchange: move |e| set_field(&mut draft, "avatarShape", e.value()),
                                    option { value: "circle", "Circle" }
                                    option { value: "rounded", "Rounded square" }
                                    option { value: "square", "Square" }
                                }
                            }
                            div { class: "field",
                                label { "Avatar decoration" }
                                select { value: text(&d, "avatarDeco"), onchange: move |e| set_field(&mut draft, "avatarDeco", e.value()),
                                    option { value: "", "None" }
                                    for id in ["neon", "holo", "dots", "sparkle", "ears", "halo", "wreath", "glitch"] {
                                        option { value: "{id}", "{id}" }
                                    }
                                }
                            }
                        }
                    }

                    div { class: "tab-panel", hidden: tab()!="extras",
                        div { class: "note-card", hidden: star,
                            b { "These are Star layout options" }
                            p { "Music, the star intro, sounds and more belong to the Star layout. Switch to it to unlock them." }
                            button { class: "btn btn-sm", r#type: "button", onclick: move |_| { set_field(&mut draft, "layout", "star".into()); tab.set("look".into()); }, i { class: "fa-solid fa-star" } " Switch to Star layout" }
                        }
                        fieldset { hidden: !star,
                            legend { "Sounds" }
                            label { class: "toggle",
                                input { r#type: "checkbox", checked: d.get("sfx").and_then(Value::as_bool) != Some(false), onchange: move |e| set_value(&mut draft, "sfx", json!(e.checked())) }
                                span {}
                                " Card sounds (visitors can turn them off from the View menu in the header)"
                            }
                            p { class: "hint", "Music now lives in the bottom player. Set it up in the Music & anime tab." }
                        }
                        fieldset { hidden: !star,
                            legend { "Card features" }
                            for (key, label) in [("showLove","Show the love button"),("showVisits","Show visit counter"),("showTime","Show my local time"),("showReactions","Show reaction buttons"),("showCta","Show “Create your own” button"),("intro","Star zoom intro when the card opens"),("confetti","Star burst after the intro"),("grid","Background grid")] {
                                label { class: "toggle",
                                    input { r#type: "checkbox", checked: d.get(key).and_then(Value::as_bool) != Some(false), onchange: move |e| set_value(&mut draft, key, json!(e.checked())) }
                                    span {}
                                    "{label}"
                                }
                            }
                        }
                        fieldset {
                            legend { "Badge display" }
                            label { class: "toggle",
                                input { r#type: "radio", name: "badgeMode", checked: text(&d, "badgeMode") != "cycle", onchange: move |_| set_field(&mut draft, "badgeMode", "all".into()) }
                                span {}
                                " All at once, side by side"
                            }
                            label { class: "toggle",
                                input { r#type: "radio", name: "badgeMode", checked: text(&d, "badgeMode") == "cycle", onchange: move |_| set_field(&mut draft, "badgeMode", "cycle".into()) }
                                span {}
                                " One by one"
                            }
                            Field { label: "Seconds between badges", value: d.get("badgeSpeed").map(|v| v.to_string()).unwrap_or_else(|| "2.6".into()), onchange: move |v: String| set_value(&mut draft, "badgeSpeed", json!(v.parse::<f64>().unwrap_or(2.6))) }
                        }
                    }

                    div { class: "tab-panel", hidden: tab()!="shop",
                        fieldset { id: "shop-options",
                            legend { "Seller shop" }
                            label { class: "toggle",
                                input { r#type: "checkbox", checked: d.get("shopEnabled").and_then(Value::as_bool)==Some(true), onchange: move |e| set_value(&mut draft, "shopEnabled", json!(e.checked())) }
                                span {}
                                " Show my shop on my card"
                            }
                            div { class: "two",
                                Field { label: "Shop name", value: text(&d, "shopTitle"), onchange: move |v| set_field(&mut draft, "shopTitle", v) }
                                div { class: "field",
                                    label { "Currency" }
                                    select { value: if text(&d, "currency").is_empty() { "auto".to_string() } else { text(&d, "currency") }, onchange: move |e| set_field(&mut draft, "currency", e.value()),
                                        option { value: "auto", "Automatic (from my country)" }
                                        option { value: "MYR", "RM · Malaysian Ringgit" }
                                        option { value: "SGD", "S$ · Singapore Dollar" }
                                        option { value: "IDR", "Rp · Indonesian Rupiah" }
                                        option { value: "BND", "B$ · Brunei Dollar" }
                                        option { value: "PHP", "₱ · Philippine Peso" }
                                        option { value: "THB", "฿ · Thai Baht" }
                                        option { value: "USD", "$ · US Dollar" }
                                    }
                                }
                            }
                            Field { label: "Seller WhatsApp", value: text(&d, "shopWhatsApp"), onchange: move |v| set_field(&mut draft, "shopWhatsApp", v) }
                            Field { label: "Note for buyers", value: text(&d, "shopNote"), onchange: move |v| set_field(&mut draft, "shopNote", v) }
                            ShopEditor { items: d.get("products").cloned().unwrap_or(json!([])), onchange: move |v| set_value(&mut draft, "products", v) }
                            div { class: "pay-block", "data-pay-editor": "",
                                "data-enabled": if d.get("payEnabled").and_then(Value::as_bool)==Some(true) { "1" } else { "" },
                                "data-amount": if d.get("payAmount").and_then(Value::as_bool)==Some(true) { "1" } else { "" },
                                "data-qr": "{text(&d, \"payQr\")}",
                                "data-fg": "{text(&d, \"payFg\")}",
                                "data-bg": "{text(&d, \"payBg\")}",
                                "data-dots": if text(&d, "payDots").is_empty() { "rounded".to_string() } else { text(&d, "payDots") },
                                "data-icon": if text(&d, "payIcon").is_empty() { "star".to_string() } else { text(&d, "payIcon") },
                            }
                        }
                        fieldset {
                            legend { "Support & donations" }
                            Field { label: "Donation link or SociaBuzz username", value: if text(&d, "donate").is_empty() { text(&d, "sociabuzz") } else { text(&d, "donate") }, onchange: move |v| set_field(&mut draft, "donate", v) }
                            Field { label: "Button text", value: text(&d, "donateLabel"), onchange: move |v| set_field(&mut draft, "donateLabel", v) }
                            Field { label: "SociaBuzz username", value: text(&d, "sociabuzz"), onchange: move |v: String| { set_field(&mut draft, "sociabuzz", v.clone()); set_value(&mut draft, "sociabuzzEnabled", json!(!v.trim().is_empty())); } }
                            p { class: "hint", "Works with SociaBuzz, Saweria, Trakteer, Ko-fi, PayPal.me or any link. Leave empty to hide it." }
                        }
                    }

                    div { class: "tab-panel", hidden: tab()!="media",
                        fieldset {
                            legend { "Bottom music player" }
                            label { class: "toggle",
                                input { r#type: "checkbox", checked: d.get("music").and_then(Value::as_bool) != Some(false), onchange: move |e| set_value(&mut draft, "music", json!(e.checked())) }
                                span {}
                                " Show the music player at the bottom of my profile"
                            }
                            Field { label: "Featured track", value: text(&d, "spotify"), onchange: move |v| set_field(&mut draft, "spotify", v) }
                            label { class: "toggle",
                                input { r#type: "checkbox", checked: d.get("musicAuto").and_then(Value::as_bool) != Some(false), onchange: move |e| set_value(&mut draft, "musicAuto", json!(e.checked())) }
                                span {}
                                " Show the full mini-player when my profile opens"
                            }
                            label { class: "toggle",
                                input { r#type: "checkbox", checked: d.get("lyrics").and_then(Value::as_bool) != Some(false), onchange: move |e| set_value(&mut draft, "lyrics", json!(e.checked())) }
                                span {}
                                " Show lyrics, when available"
                            }
                        }
                        fieldset {
                            legend { "Music I like" }
                            label { class: "toggle",
                                input { r#type: "checkbox", checked: d.get("musicOn").and_then(Value::as_bool) != Some(false), onchange: move |e| set_value(&mut draft, "musicOn", json!(e.checked())) }
                                span {}
                                " Show my Music I like collection"
                            }
                            Field { label: "Section title", value: text(&d, "musicTitle"), onchange: move |v| set_field(&mut draft, "musicTitle", v) }
                            MusicEditor { items: d.get("musicLikes").cloned().unwrap_or(json!([])), onchange: move |v| set_value(&mut draft, "musicLikes", v) }
                        }
                        fieldset {
                            legend { "Anime" }
                            label { class: "toggle",
                                input { r#type: "checkbox", checked: d.get("animeOn").and_then(Value::as_bool) != Some(false), onchange: move |e| set_value(&mut draft, "animeOn", json!(e.checked())) }
                                span {}
                                " Show my Anime section"
                            }
                            Field { label: "Section title", value: text(&d, "animeTitle"), onchange: move |v| set_field(&mut draft, "animeTitle", v) }
                            AnimeEditor { items: d.get("anime").cloned().unwrap_or(json!([])), onchange: move |v| set_value(&mut draft, "anime", v) }
                        }
                        fieldset {
                            legend { "Visitor controls" }
                            label { class: "toggle",
                                input { r#type: "checkbox", checked: d.get("themeSwitch").and_then(Value::as_bool) != Some(false), onchange: move |e| set_value(&mut draft, "themeSwitch", json!(e.checked())) }
                                span {}
                                " Let visitors switch theme"
                            }
                            label { class: "toggle",
                                input { r#type: "checkbox", checked: d.get("langSwitch").and_then(Value::as_bool) != Some(false), onchange: move |e| set_value(&mut draft, "langSwitch", json!(e.checked())) }
                                span {}
                                " Show the language selector (Star layout)"
                            }
                        }
                    }

                    p { class: "err", "{note}" }
                    div { class: "savebar",
                        span { class: if dirty { "save-state dirty" } else { "save-state" }, if dirty { "Unpublished changes" } else { "All changes published" } }
                        button { class: "btn btn-sm", r#type: "button", id: "discard-btn", onclick: move |_| {
                            if let Some(p) = (ctx.me)() {
                                let theme = text(&p, "theme");
                                draft.set(p);
                                spawn(async move {
                                    let theme = if theme.is_empty() { "flame".to_string() } else { theme };
                                    let _ = document::eval(&format!("document.documentElement.setAttribute('data-theme','{theme}')")).await;
                                });
                            }
                            note.set(String::new());
                        }, "Discard" }
                        button { class: "btn btn-accent", r#type: "button", id: "save-btn", onclick: move |_| {
                            let api = (ctx.api)();
                            let s = (ctx.session)();
                            let mut body = draft();
                            spawn(async move {
                                if let Ok(v) = document::eval("(function(){var r=document.querySelector('[data-pay-editor]');if(!r)return '';var g=function(n){var e=r.querySelector('[name=\"'+n+'\"]');return e?(e.type==='checkbox'?e.checked:e.value):''};return JSON.stringify({payEnabled:!!g('payEnabled'),payAmount:!!(r.querySelector('[data-mp-amt]')&&r.querySelector('[data-mp-amt]').checked),payQr:g('payQr'),payFg:g('payFg'),payBg:g('payBg'),payDots:g('payDots')||'rounded',payIcon:g('payIcon')||'star'})})()").await {
                                    if let Ok(pay) = serde_json::from_str::<Value>(v.as_str().unwrap_or("")) {
                                        if let Some(obj) = body.as_object_mut() {
                                            if let Some(pay) = pay.as_object() {
                                                for (k, val) in pay { obj.insert(k.clone(), val.clone()); }
                                            }
                                        }
                                    }
                                }
                                match api.put("/api/me", s.as_ref(), body).await {
                                    Ok(v) => {
                                        let slug = v.get("profile").and_then(|p| p.get("slug")).and_then(Value::as_str).unwrap_or("").to_string();
                                        ctx.me.set(v.get("profile").cloned());
                                        if let Some(p) = v.get("profile").cloned() { draft.set(p); }
                                        note.set("Published.".into());
                                        flash(ctx.toast, "Published");
                                        if !slug.is_empty() {
                                            let _ = document::eval(&format!("location.assign('/{slug}')")).await;
                                        }
                                    }
                                    Err(e) => {
                                        note.set(e.message.clone());
                                        flash(ctx.toast, e.message);
                                    }
                                }
                            });
                        }, "Publish" }
                    }
                    div { class: "account",
                        span { "{signed_as}" }
                        button { class: "linkish", r#type: "button", onclick: move |_| {
                            let api = (ctx.api)();
                            let s = (ctx.session)();
                            spawn(async move { let _ = api.post("/api/auth/logout", s.as_ref(), json!({})).await; });
                            save_session(None);
                            ctx.session.set(None);
                            ctx.me.set(None);
                        }, "Log out" }
                    }
                }

                aside { class: "preview",
                    p { class: "eyebrow", "Live preview" }
                    div { id: "preview",
                        if layout == "deck" {
                            div { class: "preview-deck",
                                StudioPreview { profile: d.clone(), layout: layout.clone(), style: style.clone() }
                            }
                        } else if layout == "builder" {
                            div { class: "preview-builder",
                                StudioPreview { profile: d.clone(), layout: layout.clone(), style: style.clone() }
                            }
                        } else {
                            div { class: "preview-basic",
                                StudioPreview { profile: d.clone(), layout: layout.clone(), style: style.clone() }
                            }
                        }
                    }
                }
            }
        }
        if qr_open() {
            div { class: "sheet studio-qr-sheet", onclick: move |_| { qr_open.set(false); ctx.widget.set(false); },
                div { class: "sheet-card", onclick: move |e| e.stop_propagation(),
                    p { class: "eyebrow", "Your card QR" }
                    div { class: "studio-qr" }
                    p { class: "studio-qr-link", "m-id.site/{slug}" }
                    div { class: "studio-qr-actions",
                        button { class: "btn btn-accent", r#type: "button", onclick: {
                            let slug = slug.clone();
                            move |_| {
                                let slug = slug.clone();
                                spawn(async move {
                                    let url = format!("https://m-id.site/{slug}");
                                    let script = format!("navigator.clipboard.writeText({})", serde_json::to_string(&url).unwrap_or_else(|_| "\"\"".into()));
                                    let _ = document::eval(&script).await;
                                    flash(ctx.toast, "Link copied");
                                });
                            }
                        }, "Copy link" }
                        button { class: "btn", r#type: "button", onclick: move |_| { qr_open.set(false); ctx.widget.set(false); }, "Close" }
                    }
                }
            }
        }
    }
}
fn query_escape(value: &str) -> String {
    url::form_urlencoded::byte_serialize(value.as_bytes()).collect()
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
    rsx! { div { class: "field", label { "{label}" } input { value: "{value}", oninput: move |e| onchange.call(e.value()) } } }
}

#[component]
fn PairList(label: String, rows: Value, onchange: EventHandler<Value>) -> Element {
    let mut list = use_signal(|| rows.as_array().cloned().unwrap_or_default());
    let stamp = rows.to_string();
    let mut seen = use_signal(|| stamp.clone());
    if seen() != stamp {
        seen.set(stamp);
        list.set(rows.as_array().cloned().unwrap_or_default());
    }
    rsx! {
        for (i, row) in list().into_iter().enumerate() {
            div { class: "pair-box",
                input { value: "{text(&row, \"platform\")}", placeholder: "Name", oninput: move |e| {
                    let mut next = list();
                    if let Some(slot) = next.get_mut(i) {
                        if !slot.is_object() { *slot = json!({"platform":"", "value":""}); }
                        slot["platform"] = json!(e.value());
                        list.set(next.clone());
                        onchange.call(json!(next));
                    }
                }}
                input { value: "{text(&row, \"value\")}", placeholder: "ID or link", oninput: move |e| {
                    let mut next = list();
                    if let Some(slot) = next.get_mut(i) {
                        if !slot.is_object() { *slot = json!({"platform":"", "value":""}); }
                        slot["value"] = json!(e.value());
                        list.set(next.clone());
                        onchange.call(json!(next));
                    }
                }}
            }
        }
        button { class: "btn ghost", r#type: "button", onclick: move |_| {
            let mut next = list();
            next.push(json!({"platform":"", "value":""}));
            list.set(next.clone());
            onchange.call(json!(next));
        }, "Add" }
        if list().is_empty() {
            p { class: "hint", "Nothing added yet. Tap Add." }
        }
    }
}

#[component]
fn MusicEditor(items: Value, onchange: EventHandler<Value>) -> Element {
    let ctx = use_context::<Ctx>();
    let mut list = use_signal(|| items.as_array().cloned().unwrap_or_default());
    let stamp = items.to_string();
    let mut seen = use_signal(|| stamp.clone());
    if seen() != stamp {
        seen.set(stamp);
        list.set(items.as_array().cloned().unwrap_or_default());
    }
    let mut link = use_signal(String::new);
    rsx! {
        div { class: "row",
            input { placeholder: "Song, album, or playlist link", value: "{link}", oninput: move |e| link.set(e.value()) }
            button { class: "btn", onclick: move |_| {
                let api = (ctx.api)();
                let raw = link();
                spawn(async move {
                    let encoded = query_escape(&raw);
                    let list_link = raw.contains("/album/") || raw.contains("/playlist/") || raw.contains("list=");
                    let mut next = list();
                    if list_link {
                        if let Ok(v) = api.get(&format!("/api/album-tracks?url={encoded}"), None).await {
                            let tracks = v.get("tracks").and_then(Value::as_array).cloned().unwrap_or_default();
                            if !tracks.is_empty() {
                                next.extend(tracks);
                                list.set(next.clone());
                                onchange.call(json!(next));
                                link.set(String::new());
                                return;
                            }
                        }
                    }
                    let meta = if raw.contains("spotify") {
                        api.get(&format!("/api/spotify-meta?url={encoded}"), None).await.unwrap_or(json!({}))
                    } else {
                        api.get(&format!("/api/yt-meta?url={encoded}"), None).await.unwrap_or(json!({}))
                    };
                    let url = if text(&meta, "url").is_empty() { raw.clone() } else { text(&meta, "url") };
                    let title = if text(&meta, "title").is_empty() { raw.clone() } else { text(&meta, "title") };
                    next.push(json!({"url": url, "title": title, "artist": text(&meta, "artist"), "art": text(&meta, "art")}));
                    list.set(next.clone());
                    onchange.call(json!(next));
                    link.set(String::new());
                });
            }, "Add" }
            button { class: "btn ghost", onclick: move |_| {
                let api = (ctx.api)();
                let raw = link();
                spawn(async move {
                    let encoded = query_escape(&raw);
                    match api.get(&format!("/api/album-tracks?url={encoded}"), None).await {
                        Ok(v) => {
                            let tracks = v.get("tracks").and_then(Value::as_array).cloned().unwrap_or_default();
                            if tracks.is_empty() {
                                flash(ctx.toast, "That album could not be split. Add keeps the whole album.");
                                return;
                            }
                            let mut next = list();
                            next.extend(tracks);
                            list.set(next.clone());
                            onchange.call(json!(next));
                            link.set(String::new());
                        }
                        Err(_) => {
                            let meta = if raw.contains("spotify") {
                                api.get(&format!("/api/spotify-meta?url={encoded}"), None).await.unwrap_or(json!({}))
                            } else {
                                api.get(&format!("/api/yt-meta?url={encoded}"), None).await.unwrap_or(json!({}))
                            };
                            let mut next = list();
                            let url = if text(&meta, "url").is_empty() { raw.clone() } else { text(&meta, "url") };
                            let title = if text(&meta, "title").is_empty() { raw.clone() } else { text(&meta, "title") };
                            next.push(json!({"url": url, "title": title, "artist": text(&meta, "artist"), "art": text(&meta, "art")}));
                            list.set(next.clone());
                            onchange.call(json!(next));
                            link.set(String::new());
                            flash(ctx.toast, "Album saved as one item");
                        }
                    }
                });
            }, "Split album" }
        }
        div { class: "mxs-list",
            for (i, item) in list().into_iter().enumerate() {
                div { class: "mxs-row",
                    span { class: "mxs-thumb",
                        if text(&item, "art").is_empty() { span { "♪" } } else { img { src: "{text(&item, \"art\")}", alt: "" } }
                    }
                    div { class: "mxs-fields",
                        strong { "{text(&item, \"title\")}" }
                        span { "{text(&item, \"artist\")}" }
                    }
                    button { class: "btn ghost", r#type: "button", onclick: move |_| {
                        let mut next = list();
                        if i < next.len() { next.remove(i); }
                        list.set(next.clone());
                        onchange.call(json!(next));
                    }, "Remove" }
                }
            }
        }
    }
}

#[component]
fn ShopEditor(items: Value, onchange: EventHandler<Value>) -> Element {
    let mut list = use_signal(|| items.as_array().cloned().unwrap_or_default());
    let stamp = items.to_string();
    let mut seen = use_signal(|| stamp.clone());
    if seen() != stamp {
        seen.set(stamp);
        list.set(items.as_array().cloned().unwrap_or_default());
    }
    let mut name = use_signal(String::new);
    let mut price = use_signal(String::new);
    rsx! {
        for item in list() {
            p { "{text(&item, \"name\")} · {item.get(\"price\").and_then(Value::as_f64).unwrap_or(0.0)}" }
        }
        div { class: "row",
            input { placeholder: "Product name", value: "{name}", oninput: move |e| name.set(e.value()) }
            input { placeholder: "Price", value: "{price}", oninput: move |e| price.set(e.value()) }
            button { class: "btn", r#type: "button", onclick: move |_| {
                let mut next = list();
                next.push(json!({"name": name(), "price": price().parse::<f64>().unwrap_or(0.0), "desc": "", "image": "", "soldOut": false}));
                list.set(next.clone());
                onchange.call(json!(next));
                name.set(String::new());
                price.set(String::new());
            }, "Add product" }
        }
    }
}

#[component]
fn AnimeEditor(items: Value, onchange: EventHandler<Value>) -> Element {
    let ctx = use_context::<Ctx>();
    let mut list = use_signal(|| items.as_array().cloned().unwrap_or_default());
    let stamp = items.to_string();
    let mut seen = use_signal(|| stamp.clone());
    if seen() != stamp {
        seen.set(stamp);
        list.set(items.as_array().cloned().unwrap_or_default());
    }
    let mut q = use_signal(String::new);
    let mut hits = use_signal(Vec::<Value>::new);
    rsx! {
        div { class: "row",
            input { placeholder: "Search AniList", value: "{q}", oninput: move |e| q.set(e.value()) }
            button { class: "btn", onclick: move |_| {
                let api = (ctx.api)();
                let query = q();
                spawn(async move {
                    if let Ok(v) = api.get(&format!("/api/anilist?q={}", query_escape(&query)), None).await {
                        hits.set(v.get("results").and_then(Value::as_array).cloned().unwrap_or_default());
                    } else if let Ok(v) = document::eval(&format!("fetch('https://graphql.anilist.co',{{method:'POST',headers:{{'content-type':'application/json'}},body:JSON.stringify({{query:'query($q:String){{Page(perPage:8){{media(search:$q,type:ANIME){{id title{{romaji english}} coverImage{{large}} seasonYear episodes format genres averageScore}}}}}}}}',variables:{{q:{}}}}})}}).then(r=>r.json()).then(j=>JSON.stringify((j.data&&j.data.Page&&j.data.Page.media)||[]))", serde_json::to_string(&query).unwrap_or_else(|_| "\"\"".into()))).await {
                        if let Ok(list) = serde_json::from_str::<Vec<Value>>(v.as_str().unwrap_or("[]")) {
                            hits.set(list);
                        }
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
        div { class: "mxs-list",
            for (i, item) in list().into_iter().enumerate() {
                div { class: "mxs-row",
                    span { class: "mxs-thumb tall",
                        if text(&item, "cover").is_empty() { span { "▣" } } else { img { src: "{text(&item, \"cover\")}", alt: "" } }
                    }
                    div { class: "mxs-fields",
                        strong { "{text(&item, \"title\")}" }
                        select { value: if text(&item, "status").is_empty() { "watching".to_string() } else { text(&item, "status") }, onchange: move |e| {
                            let mut next = list();
                            if let Some(slot) = next.get_mut(i) { slot["status"] = json!(e.value()); }
                            list.set(next.clone());
                            onchange.call(json!(next));
                        },
                            option { value: "watching", "Watching" }
                            option { value: "completed", "Completed" }
                            option { value: "hold", "On hold" }
                            option { value: "dropped", "Dropped" }
                            option { value: "plan", "Plan to watch" }
                        }
                        input { placeholder: "Category", value: "{item.get(\"cats\").and_then(Value::as_array).and_then(|a| a.first()).and_then(Value::as_str).unwrap_or(\"\")}", oninput: move |e| {
                            let mut next = list();
                            if let Some(slot) = next.get_mut(i) { slot["cats"] = json!([e.value()]); }
                            list.set(next.clone());
                            onchange.call(json!(next));
                        } }
                    }
                    button { class: "btn ghost", r#type: "button", onclick: move |_| {
                        let mut next = list();
                        if i < next.len() { next.remove(i); }
                        list.set(next.clone());
                        onchange.call(json!(next));
                    }, "Remove" }
                }
            }
        }
    }
}

#[component]
fn CanvasBits(blocks: Value, onchange: EventHandler<Value>) -> Element {
    let mut list = use_signal(|| blocks.as_array().cloned().unwrap_or_default());
    let stamp = blocks.to_string();
    let mut seen = use_signal(|| stamp.clone());
    if seen() != stamp {
        seen.set(stamp);
        list.set(blocks.as_array().cloned().unwrap_or_default());
    }
    let mut txt = use_signal(|| "Your text".to_string());
    rsx! {
        div { class: "row",
            input { value: "{txt}", oninput: move |e| txt.set(e.value()) }
            button { class: "btn", r#type: "button", onclick: move |_| {
                let mut next = list();
                let y = 24 + (next.len() as i64) * 48;
                next.push(json!({"id": format!("b{}", next.len()), "t": "text", "x": 24, "y": y, "w": 240, "h": 40, "txt": txt(), "c": "#f4f1ea", "fs": 22}));
                list.set(next.clone());
                onchange.call(json!(next));
            }, "Add text" }
        }
        for (i, block) in list().into_iter().enumerate() {
            div { class: "mxs-row",
                span { "{text(&block, \"txt\")}" }
                button { class: "btn ghost", r#type: "button", onclick: move |_| {
                    let mut next = list();
                    if i < next.len() { next.remove(i); }
                    list.set(next.clone());
                    onchange.call(json!(next));
                }, "Remove" }
            }
        }
    }
}

#[component]
fn Messages() -> Element {
    let ctx = use_context::<Ctx>();
    let mut threads = use_signal(Vec::<Value>::new);
    let mut groups = use_signal(Vec::<Value>::new);
    let mut note = use_signal(String::new);
    let mut group = use_signal(String::new);
    let mut members = use_signal(String::new);
    let mut start_slug = use_signal(String::new);
    let nav = use_navigator();
    use_effect(move || {
        let api = (ctx.api)();
        let s = (ctx.session)();
        spawn(async move {
            match api.get("/api/forum/dms", s.as_ref()).await {
                Ok(v) => threads.set(v.get("threads").and_then(Value::as_array).cloned().unwrap_or_default()),
                Err(e) => note.set(e.message),
            }
            if let Ok(v) = api.get("/api/groups", s.as_ref()).await {
                groups.set(v.get("groups").and_then(Value::as_array).cloned().unwrap_or_default());
            }
        });
    });
    rsx! {
        div { class: "wa",
            div { class: "wa-list",
                div { class: "wa-head",
                    h1 { "Chats" }
                }
                p { class: "err", "{note}" }
                div { class: "wa-new",
                    input { placeholder: "Card link, e.g. maple", value: "{start_slug}", oninput: move |e| start_slug.set(e.value()) }
                    button { class: "btn btn-sm btn-accent", r#type: "button", onclick: move |_| {
                        let slug = start_slug().trim().trim_start_matches('/').to_lowercase();
                        if !slug.is_empty() { nav.push(Route::Thread { slug }); }
                    }, "Chat" }
                }
                div { class: "wa-new",
                    input { placeholder: "New group name", value: "{group}", oninput: move |e| group.set(e.value()) }
                    input { placeholder: "Friend links, comma separated", value: "{members}", oninput: move |e| members.set(e.value()) }
                    button { class: "btn btn-sm", r#type: "button", onclick: move |_| {
                        let api = (ctx.api)();
                        let s = (ctx.session)();
                        let name = group();
                        let people: Vec<String> = members().split(',').map(|s| s.trim().to_string()).filter(|s| !s.is_empty()).collect();
                        spawn(async move {
                            match api.post("/api/groups", s.as_ref(), json!({"name": name, "members": people})).await {
                                Ok(v) => {
                                    let id = text(&v, "id");
                                    if !id.is_empty() { nav.push(Route::GroupThread { id }); }
                                }
                                Err(e) => note.set(e.message),
                            }
                        });
                    }, "Group" }
                }
                p { class: "wa-label", "Groups" }
                for g in groups() {
                    Link { to: Route::GroupThread { id: text(&g, "id") }, class: "fm-thr",
                        span { class: "fm-av", "G" }
                        div { class: "tx",
                            strong { "{text(&g, \"name\")}" }
                            p { class: "ls", "Group chat" }
                        }
                    }
                }
                p { class: "wa-label", "Direct" }
                for t in threads() {
                    Link { to: Route::Thread { slug: text(&t, "slug") }, class: "fm-thr",
                        span { class: "fm-av", "{text(&t, \"name\").chars().next().unwrap_or('M')}" }
                        div { class: "tx",
                            strong { "{text(&t, \"name\")}" }
                            p { class: "ls", "{text(&t, \"last\")}" }
                        }
                    }
                }
            }
            div { class: "wa-thread",
                p { class: "fm-empty", "Pick a chat, or start one with a card link." }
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
    let mut friends = use_signal(|| false);
    let mut room = use_signal(String::new);
    let mut title = use_signal(String::new);
    let slug_load = slug.clone();
    use_effect(move || {
        let api = (ctx.api)();
        let s = (ctx.session)();
        let slug = slug_load.clone();
        spawn(async move {
            match api.get(&format!("/api/forum/dms/{slug}"), s.as_ref()).await {
                Ok(v) => {
                    messages.set(v.get("messages").and_then(Value::as_array).cloned().unwrap_or_default());
                    friends.set(v.get("friends").and_then(Value::as_bool) == Some(true));
                    room.set(text(&v, "room"));
                    title.set(text(&v, "name"));
                }
                Err(e) => note.set(e.message),
            }
        });
    });
    let mut call = use_signal(|| "".to_string());
    let shown = if title().is_empty() { slug.clone() } else { title() };
    rsx! {
        div { class: "wa wa-open",
            div { class: "wa-list",
                Link { to: Route::Messages {}, class: "btn btn-sm", "All chats" }
            }
            div { class: "wa-thread",
                div { class: "wa-head",
                    span { class: "fm-av", "{shown.chars().next().unwrap_or('M')}" }
                    h2 { "{shown}" }
                    if friends() {
                        button { class: "btn btn-sm", r#type: "button", aria_label: "Voice call", onclick: move |_| call.set("audio".into()), i { class: "fa-solid fa-phone" } }
                        button { class: "btn btn-sm", r#type: "button", aria_label: "Video call", onclick: move |_| call.set("video".into()), i { class: "fa-solid fa-video" } }
                    } else {
                        span { class: "muted", "Calls open after you are both friends in this chat." }
                    }
                }
                div { class: "wa-msgs",
                    p { class: "err", "{note}" }
                    for m in messages() {
                        ChatBubble { body: text(&m, "body"), mine: m.get("mine").and_then(Value::as_bool)==Some(true) }
                    }
                }
                ChatBar { draft, slug: slug.clone(), group: String::new(), messages }
            }
        }
        if !call().is_empty() {
            CallSheet { kind: call(), room: room(), onclose: move |_| call.set(String::new()) }
        }
    }
}

#[component]
fn GroupThread(id: String) -> Element {
    let ctx = use_context::<Ctx>();
    let mut messages = use_signal(Vec::<Value>::new);
    let mut draft = use_signal(String::new);
    let mut note = use_signal(String::new);
    let id_load = id.clone();
    use_effect(move || {
        let api = (ctx.api)();
        let s = (ctx.session)();
        let id = id_load.clone();
        spawn(async move {
            match api.get(&format!("/api/groups/{id}/messages"), s.as_ref()).await {
                Ok(v) => messages.set(v.get("messages").and_then(Value::as_array).cloned().unwrap_or_default()),
                Err(e) => note.set(e.message),
            }
        });
    });
    let mut call = use_signal(|| false);
    let room = format!("group:{id}");
    rsx! {
        div { class: "wa",
            div { class: "wa-thread",
                div { class: "wa-head",
                    Link { to: Route::Messages {}, class: "btn btn-sm", "Back" }
                    h2 { "Group" }
                    button { class: "btn btn-sm", r#type: "button", onclick: move |_| call.set(true), i { class: "fa-solid fa-video" } " Group call" }
                }
                div { class: "wa-msgs",
                    p { class: "err", "{note}" }
                    for m in messages() {
                        ChatBubble { body: text(&m, "body"), mine: m.get("mine").and_then(Value::as_bool)==Some(true) }
                    }
                }
                ChatBar { draft, slug: String::new(), group: id.clone(), messages }
            }
        }
        if call() {
            CallSheet { kind: "video".to_string(), room, onclose: move |_| call.set(false) }
        }
    }
}

#[component]
fn ChatBubble(body: String, mine: bool) -> Element {
    let media = if body.starts_with("[[aud:") || body.starts_with("[[vid:") || body.starts_with("[[img:") {
        body.trim_start_matches("[[aud:").trim_start_matches("[[vid:").trim_start_matches("[[img:").trim_end_matches("]]").to_string()
    } else { String::new() };
    rsx! {
        div { class: if mine { "wa-b me" } else { "wa-b" },
            if body.starts_with("[[aud:") {
                audio { controls: true, src: "{media}" }
            } else if body.starts_with("[[vid:") {
                video { controls: true, src: "{media}", playsinline: true }
            } else if body.starts_with("[[img:") {
                img { src: "{media}", alt: "" }
            } else {
                "{body}"
            }
        }
    }
}

#[component]
fn ChatBar(mut draft: Signal<String>, slug: String, group: String, mut messages: Signal<Vec<Value>>) -> Element {
    let ctx = use_context::<Ctx>();
    let mut recording = use_signal(|| false);
    let mut menu = use_signal(|| false);
    rsx! {
        div { class: "wa-bar wa-compose",
            button { class: "btn btn-sm", r#type: "button", aria_label: "Stickers and notes", onclick: move |_| menu.set(!menu()),
                i { class: "fa-solid fa-bars" }
            }
            input { value: "{draft}", oninput: move |e| draft.set(e.value()), placeholder: "Message" }
            button { class: "btn btn-accent", r#type: "button", onclick: {
                let slug = slug.clone();
                let group = group.clone();
                move |_| {
                    let body = draft();
                    draft.set(String::new());
                    send_chat(ctx, slug.clone(), group.clone(), body, messages);
                }
            }, "Send" }
            if menu() {
                div { class: "wa-more",
                    for sticker in ["⭐", "🔥", "😂", "❤️", "👍", "🍁"] {
                        button { class: "wa-sticker", r#type: "button", onclick: {
                            let slug = slug.clone();
                            let group = group.clone();
                            move |_| { menu.set(false); send_chat(ctx, slug.clone(), group.clone(), sticker.to_string(), messages); }
                        }, "{sticker}" }
                    }
                    button { class: "btn btn-sm", r#type: "button", onclick: {
                        let slug = slug.clone();
                        let group = group.clone();
                        move |_| {
                            if recording() {
                                recording.set(false);
                                menu.set(false);
                                send_note(ctx, slug.clone(), group.clone(), false, messages);
                            } else {
                                recording.set(true);
                                spawn(async move { let _ = document::eval("window.__midRecord(false)").await; });
                            }
                        }
                    }, if recording() { "Send voice note" } else { "Voice note" } }
                    button { class: "btn btn-sm", r#type: "button", onclick: {
                        let slug = slug.clone();
                        let group = group.clone();
                        move |_| {
                            if recording() {
                                recording.set(false);
                                menu.set(false);
                                send_note(ctx, slug.clone(), group.clone(), true, messages);
                            } else {
                                recording.set(true);
                                spawn(async move { let _ = document::eval("window.__midRecord(true)").await; });
                            }
                        }
                    }, if recording() { "Send video note" } else { "Video note" } }
                }
            }
        }
    }
}

#[component]
fn CallSheet(kind: String, room: String, onclose: EventHandler<()>) -> Element {
    let ctx = use_context::<Ctx>();
    let video = kind != "audio";
    let room_start = room.clone();
    let room_answer = room.clone();
    rsx! {
        div { class: "call-sheet",
            h2 { if video { "Video call" } else { "Voice call" } }
            p { "Only friends in this chat can join." }
            video { id: "mid-remote", autoplay: true, playsinline: true }
            video { id: "mid-local", autoplay: true, playsinline: true, muted: true }
            button { class: "btn btn-accent", r#type: "button", onclick: move |_| {
                let token = (ctx.session)().map(|s| s.access_token).unwrap_or_default();
                let room = room_start.clone();
                spawn(async move {
                    let script = format!("window.__midCall.start({}, {}, {video}, true)", serde_json::to_string(&room).unwrap_or_else(|_| "\"\"".into()), serde_json::to_string(&token).unwrap_or_else(|_| "\"\"".into()));
                    let _ = document::eval(&script).await;
                });
            }, "Start" }
            button { class: "btn", r#type: "button", onclick: move |_| {
                let token = (ctx.session)().map(|s| s.access_token).unwrap_or_default();
                let room = room_answer.clone();
                spawn(async move {
                    let script = format!("window.__midCall.start({}, {}, {video}, false)", serde_json::to_string(&room).unwrap_or_else(|_| "\"\"".into()), serde_json::to_string(&token).unwrap_or_else(|_| "\"\"".into()));
                    let _ = document::eval(&script).await;
                });
            }, "Answer" }
            button { class: "btn ghost", r#type: "button", onclick: move |_| {
                spawn(async move { let _ = document::eval("window.__midCall.stop(true)").await; });
                onclose.call(());
            }, "End" }
        }
    }
}

fn send_chat(ctx: Ctx, slug: String, group: String, body: String, mut messages: Signal<Vec<Value>>) {
    if body.trim().is_empty() { return; }
    spawn(async move {
        let api = (ctx.api)();
        let s = (ctx.session)();
        if group.is_empty() {
            let _ = api.post(&format!("/api/forum/dms/{slug}"), s.as_ref(), json!({"body": body})).await;
            if let Ok(v) = api.get(&format!("/api/forum/dms/{slug}"), s.as_ref()).await {
                messages.set(v.get("messages").and_then(Value::as_array).cloned().unwrap_or_default());
            }
        } else {
            let _ = api.post(&format!("/api/groups/{group}/messages"), s.as_ref(), json!({"body": body})).await;
            if let Ok(v) = api.get(&format!("/api/groups/{group}/messages"), s.as_ref()).await {
                messages.set(v.get("messages").and_then(Value::as_array).cloned().unwrap_or_default());
            }
        }
    });
}

fn send_note(ctx: Ctx, slug: String, group: String, video: bool, messages: Signal<Vec<Value>>) {
    spawn(async move {
        let token = (ctx.session)().map(|s| s.access_token).unwrap_or_default();
        let script = format!("(async function(){{if(window.__midStopRecord)window.__midStopRecord();var blob=window.__midRecordPending?await window.__midRecordPending:null;if(!blob)return '';return await window.__midUpload(blob, {}, '{}');}})()", serde_json::to_string(&token).unwrap_or_else(|_| "\"\"".into()), if video { "vid" } else { "aud" });
        if let Ok(v) = document::eval(&script).await {
            if let Some(url) = v.as_str() {
                if !url.is_empty() {
                    let body = format!("[[{}:{url}]]", if video { "vid" } else { "aud" });
                    send_chat(ctx, slug, group, body, messages);
                }
            }
        }
    });
}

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
                    match api.put("/api/me", s.as_ref(), body).await {
                        Ok(v) => {
                            ctx.me.set(v.get("profile").cloned());
                            flash(ctx.toast, "Builder published");
                        }
                        Err(e) => flash(ctx.toast, e.message),
                    }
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

#[component]
fn Badges(badges: Value) -> Element {
    let items = [
        ("verified", "mid-vb-tick", "Verified", "M4 12.6l5.2 5.2L20 6.6"),
        ("seller", "mid-vb-seller", "Seller", ""),
        ("crown", "mid-vb-crown", "Special honor", ""),
        ("musicArtist", "mid-vb-music", "Music artist", ""),
    ];
    let on: Vec<_> = items.into_iter().filter(|(key, _, _, _)| badges.get(*key).and_then(Value::as_bool) == Some(true)).collect();
    let cycle = on.len() > 1;
    use_hook(|| {
        spawn(async move {
            let _ = document::eval("if(!window.__midBadgeTick){window.__midBadgeTick=setInterval(function(){document.querySelectorAll('.mid-vbs.is-cycle').forEach(function(el){var kids=[].slice.call(el.children);if(kids.length<2)return;var i=kids.findIndex(function(k){return k.classList.contains('on');});if(i<0)i=0;kids[i].classList.remove('on');kids[(i+1)%kids.length].classList.add('on');});},2600);}").await;
        });
    });
    if on.is_empty() { return rsx! {}; }
    rsx! {
        span { class: if cycle { "mid-vbs is-cycle" } else { "mid-vbs" },
            for (i, item) in on.into_iter().enumerate() {
                span { class: if !cycle || i == 0 { "mid-vb {item.1} on" } else { "mid-vb {item.1}" }, title: "{item.2}", role: "img", aria_label: "{item.2}",
                    svg { view_box: "0 0 24 24", "aria-hidden": "true",
                        path { fill: "currentColor", d: "M12 1.8l2.5 1.9 3.1-.2 1 3 2.6 1.8-.9 3 .9 3-2.6 1.8-1 3-3.1-.2-2.5 1.9-2.5-1.9-3.1.2-1-3-2.6-1.8.9-3-.9-3 2.6-1.8 1-3 3.1.2z" }
                        if item.0 == "verified" {
                            path { fill: "none", stroke: "#fff", stroke_width: "4.2", stroke_linecap: "round", stroke_linejoin: "round", d: "M4 12.6l5.2 5.2L20 6.6" }
                        } else if item.0 == "crown" {
                            path { fill: "#fff", d: "M3 8l4.5 3.6L12 4l4.5 7.6L21 8l-1.8 10.2a1 1 0 0 1-1 .8H5.8a1 1 0 0 1-1-.8z" }
                        } else if item.0 == "musicArtist" {
                            path { fill: "#fff", d: "M9 17.5a3 3 0 1 1-2-2.8V5.1l12-2.6v12.4a3 3 0 1 1-2-2.8V6.3L9 8z" }
                        } else {
                            path { fill: "#fff", d: "M5 10h14v9H5z" }
                        }
                    }
                }
            }
        }
    }
}
