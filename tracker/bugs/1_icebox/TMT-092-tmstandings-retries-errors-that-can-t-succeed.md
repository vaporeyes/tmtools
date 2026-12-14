---
id: TMT-092
type: bug
status: icebox
size: S
---

Title: tmstandings retries errors that can't succeed

## Description

retry_wait treats every failure without an HTTP status as transient (tmx.rs:75-82), so DNS, TLS and bad URL errors each wait 5 s then 15 s, and about a minute passes before the breaker stops. The not-checked note also shows the breaker's last error, which may belong to another request (main.rs:149).

## Acceptance Criteria

- [ ] Only timeouts and connection errors are retried
- [ ] Each not-checked row shows its own request's error
