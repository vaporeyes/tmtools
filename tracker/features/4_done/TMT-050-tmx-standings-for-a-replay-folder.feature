# id: TMT-050
# type: feature
# status: done


Feature: TMX standings for a replay folder

  A command that reads a large folder of TMNF replays, finds each track on TMNF-X, and
  reports where my best local time would place on that track's TMX leaderboard. TMX
  answers are cached on disk so reruns and large folders stay gentle on the site.

  API (checked 2026-11-15, host https://tmnf.exchange/api, User-Agent header required):
  - GET tracks?uid=A,B,...&fields=TrackId,UId,TrackName gives TMX ids, several UIDs per request
  - GET replays?trackId=N&fields=ReplayId,ReplayTime,Position,User.Name&count=N&after=ReplayId
    is sorted by time; Position is null for replays that don't count toward the ranking

  Scenario: Best local run per track
    Given a folder (searched recursively) of .Replay.Gbx files
    When I run the command on it
    Then each track appears once, keyed by map UID, with my best time and its checkpoint splits
    And replays that fail to parse are listed as skipped, not fatal

  Scenario: TMX id
    Given a track that is on TMNF-X
    When the command looks it up by UID
    Then the row shows its TMX id
    And a track not on TMX is reported as not found, with no standing

  Scenario: Where the local time would place
    Given a track's TMX leaderboard
    When my time is compared against the ranked replays
    Then the row shows the place my time would take, the world record, and my gap to it
    And a time equal to a ranked time places after it, as TMX ranks ties by upload order
    And the row shows the place it ties, since a tie is often my own run already on TMX
    And paging stops once the leaderboard times pass my time

  Scenario: Good neighbor
    Given a previous run that looked up some tracks
    When I run the command again
    Then cached UID lookups and leaderboards are reused instead of fetched
    And cached leaderboards older than a set age are fetched again
    And requests are sent one at a time with a pause between them and an identifying User-Agent

  Scenario: Sortable output
    When the command finishes
    Then it prints a table, and can write CSV or JSON instead

# Subtasks
- [x] Folder scan: best run per map UID with time and checkpoints (tmreplay)
- [x] TMNF-X client: batched UID lookup, paged leaderboard, User-Agent, pacing
- [x] On-disk cache with a max age for leaderboards
- [x] Placement from ranked replays, ties placed after
- [x] Show the place a tied time shares, e.g. 2 (ties 1)
- [x] CLI: folder argument, table, --csv / --json, README section
