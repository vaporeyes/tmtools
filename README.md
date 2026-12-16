# TMTools

A modular Rust + [egui](https://github.com/emilk/egui) toolset for analyzing
TrackMania Forever replays. The shell hosts independent modules in a tab bar,
and every module shares the loaded runs and one playback clock, so seeking in
any tab moves all of them:

- **Input Analyzer** - a TAS-style piano roll exact to the 10 ms physics tick,
  hold statistics, and a hold table that times each press and release against
  a second run at the same spot on the track.
- **Telemetry Graphs** - speed, gap to the focused run, steering, pedals, RPM,
  wheel contact, and slip angle, stacked on one linked time axis.
- **Trajectory Map** - a top-down view of the block grid with racing lines
  colored by speed or by time gained and lost against another run, and
  markers for braking, gas lifts, respawns, checkpoints, and sector splits.
- **Run Report** - sector times for every run on a map, split at checkpoints
  and at points you place, with the best of each sector and the theoretical
  best; every braking zone and turn with entry, slowest, and exit speeds; and
  exports of inputs (CSV or a TAS script) and telemetry (CSV).
- **Replay Viewer** - the runs in 3D with the game's own meshes and textures
  (from an asset export), or a wireframe without one, with chase, orbit, and
  overview cameras and an input HUD.
- **Gbx Inspector** - the header, header chunks, body chunk tree, and a hex
  view of any Gbx file or a replay's embedded map.
- **Map Editor** - a top-down, level-by-level block editor for a map file or
  a replay's embedded map, saving a new map the game can load.
- **Run Compare** - every run on one map as stacked input lanes on a shared
  axis, aligned by race time or track position, with a table of checkpoint
  deltas and hold statistics against a reference run.

## Screenshots

The Replay Viewer in orbit, its racing line green on the gas and red under
braking:

![Replay Viewer](docs/screenshots/replay-viewer.png)

The Input Analyzer's piano roll, with the next inputs coming up in the strip
above it:

![Input Analyzer](docs/screenshots/input-analyzer.png)

Telemetry Graphs comparing two runs by distance:

![Telemetry Graphs](docs/screenshots/telemetry.png)

The Trajectory Map, both racing lines colored by speed:

![Trajectory Map](docs/screenshots/trajectory-map.png)

The Run Report's sectors, colored against the best of each:

![Run Report](docs/screenshots/run-report.png)

The Map Editor on a generated track:

![Map Editor](docs/screenshots/map-editor.png)

A generated track in 3D, with no replay loaded:

![Generated track](docs/screenshots/generated-track.png)

## Workspace layout

```text
tmtools/
  crates/
    gbx/            Gbx container, LZO, chunk loop, node references, class IDs
    tmreplay/       replay and map parsing, input tracks, gaps, block grid
    tmassets/       asset export reading: meshes, textures, materials, data
    tmscene/        block placement, moods, and drawable map and car parts
    tmedit/         map editing: block chunk, UID and name, writing files back
    tmtools-core/   Module trait and the shared Session (runs, focus, clock)
    inputscope/     Input Analyzer module
    telemetry/      Telemetry Graphs module
    trajmap/        Trajectory Map module
    replayview/     Replay Viewer module
    runreport/      Run Report module
    runcompare/     Run Compare module
    gbxinspect/     Gbx Inspector module
    mapedit/        Map Editor module
    tmstandings/    tmstandings command: TMX standings for a replay folder
    tmtools-app/    eframe shell: tabs, run list, playback bar
```

The parsing crates have no UI dependency. `gbx` and `tmreplay` are a port of
the replay parser in
[gbx-tools-3d-node](https://github.com/vaporeyes/gbx-tools-3d-node), which
follows [GBX.NET](https://github.com/BigBang1112/gbx-net).

## Requirements

- Rust 1.95 or newer (stable).
- A GPU and driver that one of wgpu's backends supports (Metal, Vulkan,
  DX12).

## Build and run

```bash
# Run the application
cargo run -p tmtools-app --release

# Open replays straight away, on a tab, at a time in milliseconds
cargo run -p tmtools-app --release -- a.Replay.Gbx b.Replay.Gbx --tab input --time 5250

# Run the test suite
cargo test --workspace
```

Open replays with **Open...** or by dropping `.Gbx` files on the window. Any
Gbx file loads; files that are not replays are still available to the
inspector.

**Library...** opens replays from a
[gbx-tools-3d-node](https://github.com/vaporeyes/gbx-tools-3d-node) replay
service: set its address (for a private site, put the user and password in it,
as in `https://user:password@host`), search by map or player, and open one.
Downloads are kept in the system cache folder (`tmtools/library`), so they open
again with the session. `--library` opens the window at startup.

TMTools remembers the last session: the replays you had open (those still on
disk), the focused and hidden runs, placed sector splits, the playback time
and speed, the active tab, and each module's settings (camera, overlays,
graphs, filters). Files given on the command line open instead of the
remembered ones.

## Run in a browser

The app also builds for the web with [Trunk](https://trunkrs.dev), drawing
with WebGPU or WebGL:

```bash
rustup target add wasm32-unknown-unknown
cd crates/tmtools-app

# Build into crates/tmtools-app/dist, a static site any web server can host
trunk build --release

# Or build and serve at http://127.0.0.1:8080, rebuilding on changes
trunk serve --release
```

Trunk 0.22 rejects `NO_COLOR=1` in the environment; run it as
`NO_COLOR=true trunk build --release` if your shell sets that.

Open replays with **Open...** or by dropping them on the page; they are read
in the browser and never uploaded.

To draw maps with game assets, host the asset export's `api` folder next to
the page, as `dist/api`. The page looks for it when it starts and shows
"Game assets: ... from this site" when it finds one. A map fetches only the
meshes and textures it uses. When `TMTOOLS_ASSETS_DIR` is set, every Trunk
build links the export in as `dist/api` (see `Trunk.toml`), so `trunk serve`
has the assets too:

```bash
TMTOOLS_ASSETS_DIR=/path/to/export NO_COLOR=true trunk serve --release
```

Without it, the page falls back to the untextured view. To deploy, copy the
export's `api` folder into the site, and serve it from a host that answers
missing files with a 404 rather than the page.

Every tab works, with these differences from the desktop app for now:

- The page pauses for a moment while a map's meshes and textures are decoded.
- The replay library, exports from the Run Report, map saving, and the map
  generator's replay folder are desktop only.
- Opened files aren't remembered between visits; tabs and settings are.
- Characters egui's bundled fonts lack, such as Japanese or Korean in player
  names, show as boxes; the desktop app's system font fallback has no browser
  equivalent yet.

### Deploy to Cloudflare Pages

`crates/tmtools-app/deploy-pages.sh` builds the site into
`crates/tmtools-app/pages` (leaving `dist` to `trunk serve`), copies the
export in as `api`, and uploads it with Wrangler. The build also carries a
`404.html`, without which Pages would answer missing files with the page, and
a `_headers` file that caches the hashed wasm and js for a year and the export
for a day. The site is about 6,600 files and 165 MB, inside the free plan's
limits.

```bash
# Once: log in and create the project
npx wrangler login
npx wrangler pages project create tmreplays --production-branch main

# Each deploy; only changed files are uploaded
TMTOOLS_ASSETS_DIR=/path/to/export crates/tmtools-app/deploy-pages.sh
```

The site is served at `tmreplays.pages.dev`; if another account already has
that subdomain, Pages adds a random suffix, shown when the project is created.
`--build-only` stops before the upload, and `TMTOOLS_PAGES_PROJECT` picks
another project name. To try the build locally as Pages serves it, run
`npx wrangler pages dev pages` in `crates/tmtools-app`.

The export holds meshes and textures extracted from TrackMania Forever, which
belong to Nadeo and Ubisoft. Before making the site public, check that you may
redistribute them, or keep it private with Cloudflare Access.

## Game assets

The Replay Viewer can draw maps and cars with the game's own meshes and
textures. They come from an asset export made from your TrackMania Forever
install by
[gbx-tools-3d-node](https://github.com/vaporeyes/gbx-tools-3d-node)
(`npm run export -- <game dir> <export dir>`); TMTools reads the same folder
the web viewer serves and never bundles any game files.

Choose the folder with **Choose asset folder...** at the foot of the side
panel. It is remembered between launches; `TMTOOLS_ASSETS_DIR` or
`--assets DIR` override it. Without an export the viewer draws wireframes.

## Shared controls

The left panel lists loaded files and their runs (ghosts). The checkbox shows
or hides a run, and clicking a run's name makes it the focused run that
modules analyze first. The bottom bar plays, pauses, steps one tick at a
time, and scrubs the shared clock; its timeline marks the focused run's
checkpoints.

| Key     | Action                   |
| ------- | ------------------------ |
| `Space` | Play or pause            |
| `,`     | Back one tick (10 ms)    |
| `.`     | Forward one tick (10 ms) |
| `Home`  | Back to the start        |

## Input Analyzer

TMF records inputs as changes at 10 ms ticks; this module reads those events,
not the 100 ms car samples, so every press and release lands on its exact
tick.

- The piano roll has rows for Left, Right, Gas, and Brake. Bars fill to the
  share held, so analog steering shows its amount. Each hold is labeled with
  its length when it fits.
- Drag to pan, scroll to zoom, and click to seek to a tick. **Ticks** zooms in
  until each tick is a column; **Fit run** shows the whole run.
- Respawns are purple lines and checkpoints blue lines.
- **Align by track position** draws the compared run's rows where its car
  was on the track instead of at its race time, so both drivers' inputs for
  the same corner line up; hold labels keep their real lengths, and hovering
  shows the compared run's inputs at that spot along with its own clock.
- **Compare with** adds a second run's rows. The hold table then shows, for
  each press and release, when the other run did the same thing at the spot
  where this run did it: for example "0.04 earlier" means the other driver
  braked four ticks before reaching that point.
- The red **NEXT** strip under the roll names the focused run's next input
  change after the playhead and how soon it comes, for example "RELEASE
  BRAKE in 0.05 s, 5 ticks".

## Telemetry Graphs

Plots share their axis and cursor. Steering and pedals are drawn from the
exact inputs as step lines; the dashed steering line is what the car's
samples recorded. The gap plot is positive when a run is behind the focused
run at the same place on the track. Click any plot to seek.

**Slip angle** is how far the car's nose points from where it travels, across
the car's floor: positive when the car travels to the right of its nose. It
reads zero below 10 km/h across the floor, where the direction is noise.
Hovering it also shows the run's speed and which wheels are sliding there,
which helps find the angle that gains speed in a speed slide.

**X axis** switches between time and distance driven. By distance, runs line
up by where they are on the track, and a dot on each plot marks where each
rival was at the focused run's spot.

## Trajectory Map

Blocks are drawn as grid cells shaded by height; block shapes are not
modeled. The focused run's line is colored from blue (slow) to red (fast).
Brake presses are filled red dots, releases red rings, gas lifts orange
triangles, checkpoints blue diamonds with their times, and placed sector splits
white squares labeled with the sector they start. Hover the line to
read time, speed, and inputs; click it to seek there.

**Color by** switches the focused line from speed to time against another run
on the same map: green where the focused run gains, red where it loses, as
the slope of the gap between them over 0.4 s (full color at the 95th
percentile rate, shown in the legend). Gray stretches are where the lines are
too far apart to compare. Hovering then also shows the gap and its trend.

**Skidmarks** draws a dark mark under the racing lines wherever a wheel slid
on the ground, for every visible run (fainter for runs other than the focused
one), so you can see where each run's slides start and end. Marks follow
each wheel's contact point and are a tyre wide, never thinner than a few
pixels, so zoomed out a slide shows as a dark band beside the line. Each is
shaded like the Replay Viewer's, outlined with a faint fill. Hover a
mark to read its slide: when it started, how long it lasted, speed in and
out, and which wheels slid.

## Run Compare

Open any number of replays of one map; every visible run on the focused
run's map gets a lane of Left, Right, Gas, and Brake rows on one shared time
axis. The focused run is the reference and comes first.

- Drag to pan, scroll to zoom, and click to seek, as in the Input Analyzer.
  Hovering lists every run's inputs at that tick.
- **Align by track position** draws each run's inputs where its car was on
  the track relative to the reference, so inputs for the same corner line
  up; hovering then also shows each run's own clock.
- The gutter shows each run's finish against the reference. Click a run's
  name there or in the table to make it the reference; hide runs in the run
  list to leave them out.
- The **Comparison** table gives the reference's finish and checkpoint times
  and every other run's difference to them (green ahead, red behind), then
  each channel's hold count and total time held, steering changes per
  second, and respawns.

## Run Report

The **Runs** table lists each visible run on the focused run's map with its
race time, distance driven, average speed, and top speed. Distance is the
length of the car's path in meters (TrackMania's world unit), leaving out
respawn jumps; the Replay Viewer's corner display shows the distance driven so
far.

The sector table covers the focused run and every visible run on the same
map. Sectors end at each checkpoint and at each split placed with **Place
splits** on the Trajectory Map (click the focused line to place one,
right-click a split to remove it; splits are kept per map and remembered
between launches).
Each run's time at a placed split is when it passes that point, matched in
order along the track. Sector times are colored as on F1 timing screens:
purple for the fastest, green or yellow for faster or slower than the
focused run, and white for the focused run's own. Times after the fastest
show what they lose to it, and the **Best** row adds up to the theoretical
best. Clicking a time jumps to the start of that sector for that run.

**Braking and turns** lists the focused run's braking zones and turns, found
in its tick-exact inputs: inputs of one kind less than 0.25 s apart count as
one event, so a series of taps is one turn. Each row shows when it starts,
how long it lasts in seconds and ticks, the speed at its start, slowest
point, and end, the speed lost, ticks of braking within it, and how it was
steered (one hold, taps with the share held, or the analog peak). Click the
start or the slowest point to jump there; filter by braking and left or
right turns.

**Slides** lists the focused run's slides: a slide lasts while any wheel
slides on the ground, and grips shorter than 0.25 s don't end it. Each row
shows when it starts, how long it lasts, which wheels slid, the speed going
in and coming out and the change, and the largest slip angle and when.
Slides that came out faster are marked **speed slide**. The last column is
the time lost (+) or gained (-) over the slide against the run picked in
**Compare with**, in thousandths. Sort by time, speed gained, length, or slip
angle; click the start or the peak slip to jump there.

**Export the focused run** saves, through a file dialog:

- **Inputs CSV** - every recorded input event: `time_ms`, `tick`, `input`,
  and `value` (1 or 0 for buttons, the raw amount for analog inputs).
- **TAS script** - the inputs in TMInterface's script style: digital holds as
  `start-end press up|down|left|right` ranges in seconds (a hold still down at
  the finish is a lone `press`), analog steering and gas as raw `steer` and
  `gas` values, and respawns as `press enter`.
- **Telemetry CSV** - one row per sample: position, speed, gas, brake, and
  steering as the car recorded them, RPM, turbo, and how many wheels slide and
  touch the ground.
- **Slides CSV** - one row per slide: start and end times, length, wheels,
  entry and exit speed and the change, peak slip angle and when, and whether
  it gained speed.

## Replay Viewer

With an asset export set, the viewer draws the map and cars as the web viewer
in gbx-tools-3d-node does: blocks placed by the same rules (variants,
rotations, default terrain, clips, terrain modifiers), the decoration around
the track, the vehicle meshes with their wheels spinning, steering, and riding
the suspension from the ghost's samples, real textures with layered grass,
normal maps, Phong highlights from specular maps, and the map's mood (sky
gradient, sun, ambient light, and fog). It renders with wgpu into a
4x multisampled image; the map loads on a background thread and the wireframe
shows until it is ready. **Game textures** switches back to the wireframe.

Racing lines are drawn a few pixels wide at any distance (bolder for the
focused run), and yellow posts mark where the focused run took each
checkpoint; both can be switched off. The cars of runs you aren't following
are drawn as gray see-through ghosts, as the web viewer does (**Ghost other
cars**, with a slider for how opaque).

**Skidmarks** marks the ground under each wheel wherever it slid while
touching the ground, from the start of the run up to the playhead, so speed
slides and drifts show where they began and ended. Each mark is a tyre wide
and follows the wheel's contact point through the suspension; other runs'
marks are fainter, and the wireframe view draws them as thin light lines.
Marks are shaded across like the game's `GrassMarkFenceIntens` texture: dark
edges around a faint fill, the edges widened a little so they show from the
usual camera distances.

**Chase** uses each vehicle's own chase camera settings from the export;
**Orbit car** and **Overview** turn with a drag and zoom with the wheel. The
HUD shows time, speed, and the arrow keys lit to the share held.

## Gbx Inspector

Shows the header fields, header chunks, external references, and the body's
chunks in the order the readers met them, nested under the node that holds
them. Chunks are labeled with their class name and number and their raw ID.
Grayed chunks were skipped without being read. Replays stop at the
MediaTracker clip on purpose, and the walk notes where. Select any chunk to
see its bytes in hex.

## Map Editor

Opens a `.Challenge.Gbx` map, a replay's embedded map, or the focused run's
map, and shows one level of the block grid from above. Roads, start, finish,
and checkpoint blocks have their own colors, arrows show which way each block
faces, and the levels below are drawn faintly.

- Click a block to select it. Arrows move it, Shift+Page Up/Down lifts it,
  R turns it, and Delete removes it.
- Pick a block in the palette (from the asset export) to place it: the
  footprint shows green where it fits and red where it would leave the map
  or overlap another block. R turns it, Esc goes back to selecting.
- Page Up/Down and the toolbar change the level. Undo and redo are
  Ctrl+Z and Ctrl+Shift+Z.
- Save as writes the map under a new UID with the name and author login you
  enter. Use your TMF login as the author, so the game lets you open the map
  in its editor without paying coppers.

Every chunk other than the blocks and the map's identity is written back as
it was read. MediaTracker clips may refer to block names by position, so on
maps that have clips, only block types the map already uses can be placed
until you drop the clips.

## Map generator

`tmgen` builds Stadium platform/tech tracks from how real cars drove. It
follows every run in a folder of replays through its map, block by block,
and learns each connection: the block the car drove into next, where it sat,
which way it was turned, and which way the car came in. A seeded search then
chains those connections from a start line through checkpoints to a finish.
It uses only touching pieces of the style, keeps air clear above the track,
and never overlaps blocks or leaves the map.

```bash
cargo run --release -p tmgen --bin tmgen -- --library <replay folder> \
  --assets <asset export> --seed 7 --length 30 --author <your TMF login> \
  --speedups 2 --holes 1 --pillars tube
```

The tech style leaves out loops, walls, and full-speed road, uses fewer
banked and wide sweeping turns and more slopes and road-to-platform
changes, and never turns a slope straight back on itself into a bump.
Turbo pads (`--speedups`) and floor holes (`--holes`) are spread along the
track like checkpoints. Elevated pieces get pillar columns from the floor,
under every other cell where nothing is in the way: `tube`,
`inflatable:V` (V picks one of the 9 looks), or `none` to leave them
floating, as most players do.

The same seed always gives the same map. The track is written onto one of
the library's TMF Stadium maps with its blocks and medal times cleared, so
the game treats it as unvalidated: open it in the editor and drive it to
validate it. Without `--author`, the map keeps its base map's author and the
game asks for coppers to edit it. In the app, the Map Editor's **Generate**
menu does the same from a replay folder you choose, and opens the track for
editing; with no replay open, the Replay Viewer shows a loaded map file on
its own in 3D.

## TMX standings

`tmstandings` reads a folder of replays, searched recursively, and keeps the
fastest finished run for each map. It finds each map on
[TMNF-X](https://tmnf.exchange) by its UID and reports where that time would
place on the track's TMX leaderboard, along with the world record, the gap to
it, and the run's checkpoint times.

```bash
cargo run --release -p tmstandings -- <replay folder>
cargo run --release -p tmstandings -- <replay folder> --csv > standings.csv
```

Only ranked TMX replays count. TMX ranks equal times by upload order, so a
time equal to a ranked one places after it, and the row also shows the place
it ties: `2 (ties 1)` matches the record, which is often your own run already
uploaded (`tied_place` in CSV and JSON). `--json` writes JSON instead of a
table; CSV and JSON keep times in milliseconds.

The tool is gentle on TMX. It looks up UIDs 50 at a time, sends one request
per second, and pages a leaderboard only until it passes your time. Answers
are cached in the user cache folder (`tmtools/tmx`, under
`~/Library/Caches` on macOS), so a rerun only asks about new tracks and
stale leaderboards. A found TMX id is kept for good; "not on TMX" and
leaderboards are fetched again after `--max-age-hours` (default 168, a
week).
Timeouts, connection errors, and busy answers (429 and 5xx) are retried
twice, after 5 then 15 seconds or as long as TMX asks (up to 2 minutes). A
track that still fails is marked "not checked" and the run goes on; after 3
failures in a row the tool stops asking TMX, and the tracks left show why.
A rerun picks up where it stopped.

TMNF-X has no upload API: replays go through its upload form, one page per
track, while logged in. `--checklist FILE` also writes an HTML page that
walks through uploading by hand the times worth it, those that would place
in the top `--max-place` (default 50), best places first. Each row has the
track's upload link, the replay's path with a Copy button (on macOS,
Cmd+Shift+G in Finder with a copied path selects the file), and a box to tick
once uploaded; the page remembers ticks per map and time, so a regenerated
page keeps them as long as it is written to the same file, and a better time
set later shows up unticked. Times a second or more under the TMX record are
flagged to check for a shortcut first, and times that tie one on TMX, most
often the same run uploaded before, are listed at the place they tie and
flagged.

```bash
cargo run --release -p tmstandings -- <replay folder> --checklist upload.html
```

## Testing

`cargo test --workspace` covers the Gbx reader, LZO decoder, chunk loop,
input decoding, sample unpacking, input tracks and hold statistics, gaps and
press matching, the block grid, the session clock, and each module's view
math.

`crates/tmassets/tests/export.rs` decodes every mesh and texture of a real
export and checks that the names built from its data resolve. Set
`TMTOOLS_ASSETS_DIR` to the export to run it.

`crates/tmscene/tests/library.rs` checks block placement against the web
viewer's on real maps and builds every map's scene from the export; it needs
both `TMTOOLS_REPLAY_DIR` and `TMTOOLS_ASSETS_DIR`.

`crates/tmtools-app/src/library.rs` lists and downloads from a running replay
service when `TMTOOLS_SERVICE_URL` is set (such as `http://localhost:5080`).

`crates/tmreplay/tests/library.rs` compares the parser against the
TypeScript parser's output for a folder of real replays. Set
`TMTOOLS_REPLAY_DIR` to that folder to run it; without it the test is
skipped.

`crates/tmedit/tests/library.rs` writes the maps embedded in that folder's
replays back unchanged and checks they match byte for byte, then edits them
and reads the edits back. `cargo run -p tmedit --example test_batch -- <map
or replay> <out dir>` writes four copies of a map (unchanged, uncompressed,
one block removed, one block moved) for checking in the game.

## Screenshots from scripts

Set `TMTOOLS_SCREENSHOT` to a PNG path and the app saves one screenshot after
the layout settles, then exits:

```bash
TMTOOLS_SCREENSHOT=/tmp/shot.png cargo run -p tmtools-app -- a.Replay.Gbx --tab map
```

`TMTOOLS_SCREENSHOT_DELAY_MS` waits longer first, for example while a map
loads. `--time MS` seeks the playback clock, `--focus N` picks the focused
run, and `--set module.setting=value` overrides one module setting for the
run, for example:

```bash
TMTOOLS_SCREENSHOT=docs/screenshots/replay-viewer.png TMTOOLS_SCREENSHOT_DELAY_MS=9000 \
  cargo run -p tmtools-app -- a.Replay.Gbx --tab "replay viewer" --time 7450 \
  --set replayview.camera=orbit
```

The images in `docs/screenshots` were taken this way and resized with
`sips -Z 1600`.

## Wiki

The project wiki is served by bacon-wiki (a separate local project) from
this repo. Each page
is a file in `wiki/`: a short intro that can be edited in the browser, followed
by markdown pulled live from the repo. The pages are:

- `wiki/tmtools.md` - this README.
- `wiki/docs.md` - every markdown file under `docs/`.
- `wiki/specs.md` - every markdown file under `specs/`.

A page lists what it shows in its front matter. An entry ending in `/` takes
every `.md` file under that folder, so new docs and specs appear without a new
page:

```markdown
---
title: Specs
embeds:
  - specs/
---
Intro text, edited in the browser.
```

Run the wiki from a bacon-wiki checkout. It keeps its own bare clone and
serves `main` at http://127.0.0.1:4568:

```bash
uv run bacon-wiki serve --clone ~/wiki-clones/tmtools \
  --remote https://github.com/vaporeyes/tmtools.git
```

Reading needs nothing. Saving an intro or creating a page needs an
`X-Forwarded-Email` header (normally set by a login proxy) and commits
straight to `main` as that person. Change `embeds` with a normal commit.
To check that every embed resolves before pushing:

```bash
uv run --directory <bacon-wiki checkout> bacon-wiki check --repo . --worktree
```

## Known limitations

- Binary Gbx files from TrackMania Forever, TrackMania 2 (ManiaPlanet), and
  earlier are read. Older replays (Nations ESWC) are read from their own
  ghost and input chunks; one that has a MediaTracker clip opens without
  inputs, as the clip comes before them and can't be stepped over.
- TM2020 ghost files (`.Ghost.Gbx`) are read for the car's recorded states
  and inputs, but carry no map, so the run is shown without blocks. TMF's
  Stadium car stands in for TM2020's in the Replay Viewer. The state stores
  RPM in one byte, read as hundreds of RPM.
- TM2 Stadium maps are drawn with TMF's blocks, lowered to TMF's floor;
  blocks TM2 added have no mesh in the export and are skipped. The Map
  Editor writes TM2 maps back but can't add new block types to them.
- The Map Editor and generator don't add the pillars or clip connections the
  game's own editor adds; saved and generated maps are unvalidated.
- The generator has no physics: every connection it uses was driven by a real
  player, but a sequence of them isn't guaranteed to be drivable at speed.
- TMUnlimiter maps hide their real blocks, so their maps show only the runs.
- Without an asset export, block cells are one grid square each and ground
  height comes from a small table of environment and map sizes.
- The textured view leaves out the faint specular term of three.js's
  standard material and night lightmaps; materials the web viewer
  draws as see-through are drawn the same way here.

## License

MIT. Class ID tables come from GBX.NET (MIT).
