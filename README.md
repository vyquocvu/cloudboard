# Cloudboard (Unofficial Dashboard for Cloudflare)

A lightweight, native desktop dashboard for managing Cloudflare zones, DNS records, cache, and development mode — built with **Rust**, **[egui / eframe](https://github.com/emilk/egui)**, and the **[Cloudflare API v4](https://developers.cloudflare.com/api/)**.

> **Disclaimer:** Cloudboard is an independent, unofficial client and is not affiliated with, endorsed, or sponsored by Cloudflare, Inc.

## Features (MVP)

- **Local-first API Token Auth**: Uses scoped Cloudflare API Tokens stored locally on your machine (or read from `CLOUDFLARE_API_TOKEN`).
- **Non-blocking Async Architecture**: Runs HTTP requests on a background `tokio` runtime and communicates with the `egui` UI thread via channels (`mpsc`) + `ctx.request_repaint()`.
- **Zones Sidebar**: Lists accessible zones with live search, status badges, and plan info.
- **Overview & Quick Actions**: View zone metadata, name servers, toggle **Development Mode**, and trigger quick cache purges.
- **DNS Manager**: Filter DNS records, add new records (`A`, `AAAA`, `CNAME`, `TXT`, `MX`, `NS`), toggle Cloudflare Proxy (Proxied / DNS Only), and delete records.
- **Cache Purge**: Purge everything (with confirmation) or purge specific URLs.

## Recommended Minimum API Token Permissions

Create a Custom API Token at `dash.cloudflare.com/profile/api-tokens` with only the permissions you need:

| Scope | Permission | Access | Purpose |
| :--- | :--- | :--- | :--- |
| Zone | Zone | Read | List domains and zone details |
| Zone | DNS | Edit | View, create, toggle proxy, and delete DNS records |
| Zone | Cache Purge | Purge | Purge everything or specific URLs |
| Zone | Zone Settings | Edit | Read and toggle Development Mode |

## Getting Started

### Prerequisites

- Rust toolchain (`rustup` / `cargo` 1.80+)

### Run locally

```bash
cargo run --release
```

Optionally pass your API token via environment variable:

```bash
CLOUDFLARE_API_TOKEN="your_scoped_token" cargo run --release
```

## Project Structure

```text
src/
├── main.rs          # Native window bootstrap (eframe)
├── config.rs        # Local config persistence (~/.config/cloudboard/config.json)
├── state.rs         # Async Tokio bridge & UI event messages
├── app.rs           # Main CloudboardApp state & eframe::App implementation
├── api/
│   ├── mod.rs
│   ├── client.rs    # Typed async Cloudflare API v4 client (reqwest + rustls)
│   └── models.rs    # Serde request/response models
└── ui/
    ├── mod.rs       # Layout composition (top bar, sidebar, tabs, status bar)
    ├── overview.rs  # Zone overview & Development Mode toggle
    ├── dns.rs       # DNS records table & create-record form
    ├── cache.rs     # Purge everything & purge by URLs
    └── settings.rs  # API Token setup, verification & permission guide
```

## Push to GitHub

Extract this archive into your local `cloudboard` folder, then run:

```bash
git init
git add .
git commit -m "feat: initial Rust egui MVP for Cloudboard"
git branch -M main
git remote add origin https://github.com/vyquocvu/cloudboard.git
git push -u origin main
```
