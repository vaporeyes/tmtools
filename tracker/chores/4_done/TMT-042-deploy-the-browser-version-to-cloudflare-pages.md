---
id: TMT-042
type: chore
status: done
---

Title: Deploy the browser version to Cloudflare Pages

## Description

deploy-pages.sh builds, copies the asset export in, and uploads with Wrangler to the tmreplays project at tmreplays.pages.dev.

## Acceptance Criteria

- [x] 404.html keeps missing files missing
- [x] _headers caches hashed wasm and js for a year and the export for a day
- [x] README Pages setup points at tmreplays

## Commits

- d61a6de
- cd809bd
- a233505
