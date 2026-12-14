---
id: TMT-082
type: bug
status: icebox
size: S
---

Title: tmstandings scan follows symlink loops and stops on one unreadable folder

## Description

crates/tmstandings/src/scan.rs:51-61 uses path.is_dir(), which follows symlinks, so a link to a parent folder recurses without end; and one unreadable subfolder fails the whole run. Files are also read whole with no size limit.

## Acceptance Criteria

- [ ] Symlinked folders are not followed
- [ ] Unreadable folders and oversized files are skipped with a reason
