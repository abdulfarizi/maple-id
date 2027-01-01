# M-ID

M-ID is a digital ID card: one link for game handles, streams, socials, music, anime, messages, and a small digital marketplace.

This version is written in Rust.

- `crates/mid-app` is the website and the Android app. One Dioxus UI is compiled to WebAssembly for the browser and to an Android APK.
- `crates/mid-server` is the Rust HTTP server. It serves the website and implements the `/api` routes.
- `crates/mid-core` holds profile packing, link cleaning, and owner checks shared by the server.
- `sql/` is the existing Supabase schema. Accounts, cards, the feed, and storage stay in the same Supabase project, so existing cards keep working.
- `legacy/` is the previous JavaScript site, kept for reference.
- `android/M-ID.apk` is a debug build for arm64 phones and x86_64 emulators.

## What the app includes

- Home with link claiming, sign up, log in, password reset, and Google sign-in
- Explore directory with search and visit/like sorting
- Public cards with visits, likes, reactions, games, socials, music, anime, shop, and anonymous notes
- Studio for identity, links, look, music, anime, shop, and contact, plus the free-canvas builder
- Feed with posts, comments, and likes
- Private messages, alerts, and the anonymous inbox
- Marketplace browsing, orders, payment status, and seller item management
- Owner badge tools
- Light and dark mode
- A music bar for uploaded songs, with YouTube and Spotify links

## Run the website

```bash
# Build the web bundle (needs the Dioxus CLI and the wasm target)
rustup target add wasm32-unknown-unknown
cargo install dioxus-cli --version 0.7.10 --locked
(cd crates/mid-app && dx build --platform web --release)
rm -rf dist && mkdir dist
cp -a target/dx/mid-app/release/web/public/. dist/

cargo build -p mid-server --release
MID_DIST=dist PORT=8080 ./target/release/mid-server
```

Open http://127.0.0.1:8080.

Optional server environment variables, same roles as the previous site:

| Variable | Used for |
| --- | --- |
| `SUPABASE_SERVICE_ROLE_KEY` | Marketplace orders, seller tools, and payment matching |
| `SPOTIFY_CLIENT_ID`, `SPOTIFY_CLIENT_SECRET` | Spotify titles, artwork, and album splitting |
| `YOUTUBE_API_KEY` | Splitting YouTube playlists |
| `RESEND_API_KEY`, `MAIL_FROM` | Order emails |
| `MID_ORIGIN` | Password-reset and Google return address |

Without the service role key, public cards, Explore, login, Studio, and the feed still work. Marketplace checkout stays unavailable.

## Android

The APK talks to `https://m-id.site` by default. Settings can point it at another M-ID server.

Rebuild:

```bash
rustup target add aarch64-linux-android x86_64-linux-android
export ANDROID_HOME="$HOME/Android/Sdk"
export NDK_HOME="$ANDROID_HOME/ndk/26.1.10909125"
(cd crates/mid-app && dx build --platform android --release --target aarch64-linux-android --no-default-features --features mobile)
```

The debug APK is written under `target/dx/mid-app/release/android/`.

## Deploy

The previous Vercel setup served static HTML and Node functions. This version needs the Rust server, because the browser app calls `/api` on the same host. Run `mid-server` behind HTTPS, with `MID_DIST` pointing at the built web files. A static host alone cannot run login, Studio, or the feed.
