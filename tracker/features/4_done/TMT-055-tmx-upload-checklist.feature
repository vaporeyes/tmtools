# id: TMT-055
# type: feature
# status: done
# size: M

Feature: TMX upload checklist

  TMNF-X has no upload API; replays go through a logged-in browser form, one page per
  track (/replayupload/{trackId}). tmstandings already knows each track's TMX id and where
  my time would place, so it can write a page that walks me through uploading the replays
  worth uploading, one by one, without automating my TMX login.

  Scenario: Only times worth uploading
    Given a tmstandings run over my replay folder
    When I ask for a checklist with a place cutoff (default 50)
    Then the page lists each track whose time would place at or above the cutoff, best places first
    And tracks not on TMX or not checked are left out

  Scenario: One row per upload
    Given the checklist page
    Then each row has the track's upload link, the replay file's path to copy, my time, place, and gap
    And a tie shows the place it ties

  Scenario: Suspicious records
    Given a time that beats the TMX record by a second or more
    Then its row is flagged to check for a shortcut before uploading

  Scenario: Remembers progress
    When I tick a row as uploaded
    Then the page counts it, dims it, and remembers it the next time I open the page

# Subtasks
- [x] Row carries the replay path (also in CSV and JSON)
- [x] checklist module: filter, sort, flag, escape, self-contained HTML
- [x] --checklist FILE and --max-place N, README section
