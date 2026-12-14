---
id: TMT-083
type: bug
status: icebox
size: S
---

Title: Spreadsheet formulas can run from exported names

## Description

tmstandings CSV (report.rs:92 csv_field) and tmreplay inputs_csv (export.rs:18) write names from replays: a player named =HYPERLINK(...) runs as a formula in Excel or Sheets. inputs_csv doesn't quote at all, so a comma or line break in an input name breaks the row.

## Acceptance Criteria

- [ ] Fields starting with = + - @ tab or CR get a leading quote
- [ ] inputs_csv quotes fields like csv_field
