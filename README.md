# Taiwan Government Application Portal / 政府申請整合平台

Part of the Taiwan disaster-resilience & civic-tech open-data suite (public service access). See [Taiwan Disaster Resilience & Civic Tech Open Data](https://thorughbred78ai-svg.github.io/resilience.html). `cannot_judge` never means safe.

## Docker (one command)

```bash
docker run --rm -p 127.0.0.1:8938:8938 ghcr.io/thorughbred78ai-svg/taiwan-gov-application-portal:latest
# then open http://127.0.0.1:8938/
```

Or build locally: `docker compose up --build`. The container binds
`0.0.0.0:8938` internally; the example publishes on loopback only.
This service has no login by default — do not expose it to the public
internet without a reverse proxy / access control. Docker 一鍵啟動如上；
預設僅綁本機，對外暴露前請加存取控制。


[繁體中文](#繁體中文) | [English](#english) | [日本語](README.ja.md) | [한국어](README.ko.md) | [Français](README.fr.md) | [Deutsch](README.de.md)

> **Pain point:** Taiwan government applications are scattered across agencies. This flagship searches 16 application categories by keyword, recommends similar services, gives preparation checklists and links only to official `.gov.tw` sites — without collecting personal data or submitting anything for you.

**Static hosted demo:** https://thorughbred78ai-svg.github.io/flagship-demo.html#taiwan-gov-application-portal · **Local:** `cargo run --release` → http://127.0.0.1:8938

![Screenshot](docs/screenshot.png)

## Use cases / When to use

- Find which Taiwan agency handles an application and what documents to prepare.
- Discover similar government services you may also qualify for.
- Track preparation progress locally in your browser.

Not for: Not an official government website; it never collects personal data or submits applications, and final requirements are on the official .gov.tw pages.

## Architecture

![Government Application Portal architecture: citizen keyword search across 16 categories in a Rust portal returns agency, verification, documents and steps with checklist JSON and localStorage progress, linking only to official .gov.tw sites with no personal-data collection or submission endpoint.](docs/architecture.png)

<details>
<summary>Architecture diagram source (Mermaid)</summary>

```mermaid
flowchart LR
  USER[Citizen search: 16 categories] --> PORTAL[Rust axum portal]
  PORTAL --> CHECK[Checklist JSON + localStorage progress]
  PORTAL --> GOV[Official .gov.tw links only]
  PORTAL -.-> NONE[No personal data / no submission]
```

</details>


[![License: MIT OR Apache-2.0](https://img.shields.io/badge/License-MIT-yellow.svg)](LICENSE)
[![Rust](https://img.shields.io/badge/Rust-axum-orange.svg)](https://www.rust-lang.org/)
[![Creator](https://img.shields.io/badge/Creator-HHHuang-blue.svg)](https://github.com/thorughbred78ai-svg)

## English

- Keyword + similar-application search across household registration, tax, land, labour/health insurance, transport, police, immigration, subsidies, procurement, business, construction, water and social welfare.
- Each result: responsible agency, identity-verification method, documents to prepare, steps, progress-check method and official website link.
- Checklist JSON download; progress tracking stays in browser localStorage and can be exported.
- Security first: no personal-data collection, no credential storage, no document upload, no submission endpoint, CSP/security headers, binds `127.0.0.1` by default.
- No result means `cannot_judge`, not that a service does not exist. Eligibility, forms, fees and progress follow the official agency.

## 繁體中文

- 關鍵字與相似申請搜尋，涵蓋戶政、稅務、地政、勞健保、監理、警政、移民、補助、採購、工商、建管、水利、社福長照等 16 類。
- 每項提供承辦機關、驗證方式、準備文件、步驟、進度查詢方式與官方網站連結。
- 申請清單 JSON 下載；進度只存瀏覽器 localStorage，可匯出。
- 資安第一：不蒐集個資、不存憑證、不上傳證件、無代送端點、具資安標頭、預設綁 `127.0.0.1`。
- 查無結果為 `cannot_judge`，不代表服務不存在；資格、書表、費用與進度以官方機關為準。

## Run / 執行

```sh
cargo run --release   # http://127.0.0.1:8938
```

## API

`GET /api/catalog?q=` · `GET /api/catalog/{id}` · `GET /api/checklist/{id}` · `GET /api/security` · `GET /api/ai/status` · `GET /api/evidence` · `GET /api/health`

See `docs/GOV-APPLICATION-PORTAL.md`, `docs/DEMO.md`, `docs/API.md`, `SKILL.md`, `mcp/README.md`, `telegram/README.md` (example only, not connected).

Creator: HHHuang · License: MIT OR Apache-2.0. Unofficial open-source tool; not a government service.
