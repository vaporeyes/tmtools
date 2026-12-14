---
id: TMT-062
type: bug
status: done
size: S
---

Title: Replay names can inject lines into an exported TAS script

## Description

The TAS script's first line is a '# title' comment holding the replay's nickname and map name. A name with a line
break in it added real command lines to the script, which the user then runs in TMInterface.

## Acceptance Criteria

- [x] Control characters in the title become spaces, so the title stays one comment line
- [x] A test with an injected command in the title
