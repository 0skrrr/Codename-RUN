# Map and hex grid

Status: the app draws the game map described under [Game map in the app](#game-map-in-the-app). The prototype and its hex lab stay for trying ideas. See [ADR 0003](../decisions/0003-hex-overlay-on-osm.md).

## Game map in the app
`GameMap` in `apps/client/src/features/map` draws everything on one MapLibre map. It needs no server and no Tauri, so the map viewer can use it too.

- **The town is a game board.** Every ground hex has one colour: forest, green, built, water or open. Roads and paths lie on top, with street names when zoomed in.
- **Territory** is drawn as whole areas with a soft glowing border. Thin or tiny areas get less smoothing and a narrower glow (`board/outline.ts`): full smoothing shrinks a single hex to a dot, and a wide glow crosses itself and draws a star. Zoomed in, every hex shows its strength. Your land always has the same colour. Rivals get colours that differ from their neighbours and stay the same while the map moves.
- **Trade routes** are chains of hexes on the same map. A bigger hex carries more per day.
- **Zoomed out**, hexes merge into bigger ones. A big hex gets a colour when more than half of it is claimed; the biggest owner wins. Your own land always shows.
- **All colours and sizes come from the [live settings](live-settings.md)** (`theme.*.map`). Changing them needs no new app.

### Map data
One town is one file, `apps/api/map-areas/<id>.json.gz`, built into the server and served at `GET /v1/map/areas/{id}`. Zlín has 635 KB. The app downloads it once and again when its version changes, so the map works offline and never loads anything from other servers.

Make it from the converted data (about half a minute):
```bash
node packages/osm/src/cli/pack.ts data/geojson/zlin-district apps/api/map-areas/zlin.json.gz
```
- `terrain`: for each H3 hex of resolution 7, one digit per resolution 11 hex inside it.
- `roads`: class, name and the line as steps from point to point.

The data is © OpenStreetMap contributors under the ODbL. The app shows this on the map.

### What the app asks for
It asks for the visible box plus a margin, every 30 seconds and after every move. Small boxes come as single hexes, bigger ones as counts per bigger hex.

## Map data prototype

A pipeline for testing how to draw the map from raw OpenStreetMap data, using the Zlín district (okres Zlín) as the example.

```
Geofabrik (Czech Republic .pbf) ──osmium──▶ data/osm/zlin-district.osm ──convert──▶ data/geojson/zlin-district/*.geojson ──▶ map viewer
```

### Run it
```bash
pnpm install
pnpm osm:fetch:zlin      # first run downloads the Czech Republic (~950 MB), then cuts out okres Zlín
pnpm osm:convert:zlin    # .osm → one GeoJSON file per layer + manifest.json
pnpm map:dev             # opens the viewer at http://localhost:5173
```
The viewer shows `zlin-district` by default. Any other converted dataset opens with `?dataset=<folder-name>`, e.g. `?dataset=small-town` after converting the test fixture:
```bash
node packages/osm/src/cli/convert.ts packages/osm/test/fixtures/small-town.osm data/geojson/small-town
```

### Where the pieces live
| Part | Path | Job |
|---|---|---|
| Extract script | `packages/osm/src/cli/extract.ts` | Downloads the Geofabrik country extract (cached) and cuts out one OSM boundary with osmium. |
| Parser | `packages/osm/src/parse.ts` | Streams `.osm` XML into nodes, ways and relations. |
| Layer builder | `packages/osm/src/layers.ts`, `classify.ts` | Turns OSM elements into GeoJSON layers by their tags. |
| Convert script | `packages/osm/src/cli/convert.ts` | Runs the parser and layer builder, writes files the viewer loads. |
| Viewer | `prototypes/map-viewer` | MapLibre page that draws the layers with our own colours. |

### Decisions and gotchas
- **The map data is not in git.** The Zlín `.osm` is hundreds of MB. GitHub rejects files over 100 MB, and every version would stay in history forever. `data/osm/` and `data/geojson/` are gitignored; the fetch script recreates them. The only OSM file in git is the tiny hand-written test fixture.
- **Map data comes from Geofabrik, not Overpass.** Public Overpass servers timed out on an area this size again and again. Geofabrik publishes a fresh country extract daily; we download it once and cut areas out locally, which takes seconds and never fails on someone else's server load.
- **osmium is required.** `brew install osmium-tool` on macOS, `apt install osmium-tool` on Linux. The extract script checks for it and says so.
- **The country file is cached.** `data/osm/czech-republic-latest.osm.pbf` is reused on later runs. Pass `--refresh` to download today's version: `node packages/osm/src/cli/extract.ts 440923 data/osm/zlin-district.osm --refresh`. Set `GEOFABRIK_PBF_URL` to use another country.
- **Which area:** okres Zlín is OSM relation `440923`. Other areas work by passing another relation id: `node packages/osm/src/cli/extract.ts <relation-id> data/osm/<name>.osm`. Find ids on openstreetmap.org by searching the place and opening its boundary relation.
- **Shapes crossing the border are kept whole.** osmium's `smart` strategy includes complete forests, lakes and roads that cross the district boundary, so they don't get cut or dropped.
- **The parser streams.** The whole file never sits in memory as text, only the parsed elements do.
- **Areas vs lines:** a closed way is an area only if its tags say so (building, landuse, water…). A closed `highway` such as a roundabout stays a line.
- **Multipolygons** (big forests, lakes with islands) are assembled from their member ways. If some member ways were missing from the file the ring couldn't close and the shape would be skipped; the `smart` extract strategy avoids that.
- **Coordinates are rounded to 6 decimals** (about 10 cm), which shrinks the GeoJSON noticeably.
- **No outside map tiles.** The viewer draws only what is in our data, so we see exactly what OSM gives us. Buildings appear from zoom 13 and footpaths from zoom 12, to keep the zoomed-out view fast.
- **MapLibre worker in Vite:** MapLibre runs a web worker from a separate file. Vite's dependency pre-bundling breaks the path to it, so `maplibre-gl` is excluded from pre-bundling, and the worker URL is set explicitly so production builds include the file.
- **Production builds copy the data.** `vite build` copies `data/geojson/` into the build output. That's fine for the prototype; a real app would serve map data from the API or tiles.

## App view
`http://localhost:5173/app.html` (linked from the hex lab) shows the real app's map in the prototype. It can't drift from the app, because nothing is copied:

- It **draws with the app's own code**: `GameMap`, `applyTheme` and the API types from `apps/client`.
- **Colours, looks and limits come from the [live settings](live-settings.md) catalog**, and so do the demo's game numbers.
- The ground is the packed Zlín file the server sends to the app, so this page needs no converted map data.

Every look setting the admin panel has can be changed here for light and dark. **Copy my changes** puts the changed settings on the clipboard under the same keys, ready for the admin panel or the catalog. Changes stay in this browser and never reach players.

The **demo town** is made up. Players run loops on real streets, and `src/app/capture.ts` repeats the server's rules: a pass claims a free hex, strengthens your own, or wears a rival's down; a closed loop claims only free hexes inside. Fading, rides and pauses are left out. Strategic points are only roughly placed. If the capture rules on the server change, change `capture.ts` too.

Use the app view to judge what players will see, and the hex lab to try ideas the app can't do yet.

## Hex lab

The viewer's **Hex lab** panel is for deciding how the game should look. Every visual choice is a setting you can flip while looking at real Zlín streets:

| Group | What you can try |
|---|---|
| View | Flat top-down or 2.5D raised hexes, camera tilt |
| Base map | Map colours (dark *night* by default to match the panel's Adris.dev look, standard OSM, soft *paper*, bright *playful*, deep violet *arcade*), fade the map, 3D buildings |
| Game board | Draw the town as hex terrain tiles (water, forest, green, built-up, open) instead of the detailed map, show roads and paths on top, road width and opacity, zoom at which small streets appear, tile size (gaps) and rounded corners |
| Hex grid | On/off, hex size (H3 resolution 7–13, shown as edge length in metres), line colour, width, opacity |
| Territories | Fill / border / both / glowing border with a soft inside, glow width, smooth borders, border around every hex or around the whole area, opacity, border width, how far territory spreads around a run, height in 2.5D, different height per player |
| Player colours | Palette (pastel, vivid, candy, cool rivals), your own colour kept away from rivals, number of rival colours, colour strength, brightness, turning the whole colour wheel, border tone, how visible rivals are |
| Zoomed-out view | Simplify into bigger hexes when zoomed out, smallest hex size on screen, minimum dominance to colour a hex, fade contested areas, grid follows the simplified size |
| Runs | Line / hexes it crossed / both, width, opacity, dashed |
| Trade routes | Line / chain of hexes / both, hex chain at the grid's hex size or its own (H3 resolution 7–13), opacity (default 0.6, so routes stay readable inside and outside territories without outshining them; moving packets stay fully visible), width fixed or by bandwidth, colour fixed or low→high bandwidth gradient, hex edge colour, hex size and rounding, how visible other players' routes are, height in 2.5D, your moving shipments as resource icons, with speed and icon size; click a route for capacity and usage |
| Demo scenario | Random seed, up to 200 players, runs per player, run length, number of trade routes (up to 60), how much bandwidth varies along a route, play area radius, % of the map filled by territories, merging small islands, "generate around current view" |

### Ready-made looks
Five presets in `prototypes/map-viewer/presets/` are a starting point; load them with *Load* in the Presets group.
- **night-board:** dark map, 2.5D with low raised territories and 3D buildings, white trade routes. Player colours glow against the dark ground, and white flows can't be mistaken for any player.
- **game-board:** the town as dark hex tiles, filled with 30 players' territories and 24 trade routes drawn as hexes that grow and shrink with their bandwidth. Roads and paths stay visible on top as running references.
- **playful-board:** the suggested look. Soft light ground, your land in warm orange, quiet cool rivals with glowing borders, your trade routes in dark indigo.
- **arcade-board:** the same composition on deep navy, with brighter borders and light trade routes.
- **paper-board:** the same scenario flat on soft, light map colours with charcoal trade routes.

Why custom map colours: the standard OSM palette is saturated (green forests, salmon paths, purple borders), so player colours fight it even when the map is faded. The *paper* and *night* palettes keep the same layers but move everything to near-neutral tones, leaving strong colour to the game.

### Game board
Each hex gets one terrain from the OpenStreetMap layers, checked in this order (areas are tested at the hex centre): water (lakes and rivers; streams are too thin and are ignored), built-up (a corner of at least one building lies inside the hex), forest, green (meadows, parks, fields), open.

- Roads and paths are drawn above territories but below trade routes, so a player can still recognise where they run.
- Zoomed out, tiles switch to bigger hexes so there are never too many to draw. Tiles can therefore be bigger than territory hexes at the same zoom.
- Terrain is read from the buildings, land cover and water files the first time the game board is switched on. Those files are large, so the first switch takes a few seconds; afterwards it is kept in memory.

### Variable bandwidth
A trade route is split into pieces of about 400 m and every piece has its own bandwidth. The narrowest piece limits the whole route, so *in use* is measured against that one. With width set to *by bandwidth*, hexes get smaller where the route is narrow. Where routes share a hex, the widest one is drawn. Clicking a route shows the capacity at that spot and at its narrowest part. *Bandwidth variation* at 0% makes a route equally wide everywhere.

### Crowded maps
*Map filled by territories* grows every player's territory outward from their runs, one ring at a time and all players at the same pace, until that share of the *play area* (a circle around the scenario centre) is claimed. That gives neighbourhood-like areas and a full map without thousands of fake runs. For tiny hex sizes the growth runs on a coarser grid (at most 150,000 hexes) and is then split back down. Beyond the 8 hand-picked player colours, extra players get evenly spread hues.

### Zoomed-out simplification
Zoomed out, the real-size hexes would be specks. With *Simplify when zoomed out* on, the lab switches to coarser H3 hexes whenever hexes would be smaller than the chosen number of pixels on screen. Every H3 hex has one parent about 7× bigger, so each big hex gathers the small hexes inside it and takes the colour of the player who owns the most of them. Details like exact borders disappear on purpose.

- *Who gets a big hex* picks the rule: **most of the claimed land** (the leader among owned small hexes wins, even if most of the area is unclaimed) **at least 50% of the whole hex**, the default (one player must own at least half of the big hex's entire area, unclaimed land included; since an H3 hex splits into 7 children per level, an exact 50% tie cannot happen), or **over 50% claimed, biggest owner wins** (more than half of the big hex's area must be claimed by anyone, and the player with the largest share takes it). *Minimum dominance* only applies to the first rule.
- *Minimum dominance* leaves a big hex uncoloured unless its leader owns at least that share of the owned hexes inside it.
- *Fade contested areas* makes big hexes more transparent the closer the fight is (2.5D blocks don't fade; MapLibre can't vary extrusion opacity per hex).
- The panel shows which resolution is being drawn, e.g. "resolution 7 (edge ≈ 1,406 m)".

### The demo scenario is fake
There is no game server yet, so the lab invents a scenario: each player gets a home intersection and does random walks along real roads from it. Territory is every hex a run crossed, plus N rings around it; contested hexes go to whoever ran through them more. Trade routes follow the shortest road path between two players' homes, so they connect territories (falling back to a random walk when there are fewer than two players), with a capacity of 100,000–2,000,000 resources per hour at their narrowest part. Each route carries shipments of 10,000–90,000 resources (wood, stone, iron, gold or food) until it is 20–95% full; the first shipment on every route is always yours so the demo always shows something moving.

### Shipments and route details
- Only **your** shipments (the first player) move on the map, drawn as pixel-art resource icons. Other players' traffic is invisible while travelling, because in the game you shouldn't see what others send.
- **Click a trade route** (line or hexes) to see its capacity at that spot and at its narrowest part, how much of it is in use (with a bar), how much of that is yours, and how many shipments are on it.
- The icons are original 8×8 pixel grids drawn in `src/lab/resourceIcons.ts` and turned into MapLibre images at start-up, so there are no image files to license or load. They are deliberately not copies of any game's textures. The same seed always gives the same scenario, so a saved preset shows the same picture for everyone.

### Sharing a view
The address bar always holds the current view as `#zoom/latitude/longitude/bearing/pitch`. Copy the link to show someone exactly what you're looking at; combine it with a preset for the full picture.

### Saving settings
- **Automatically:** the current settings are kept in your browser and come back on reload.
- **Named presets (shared):** with `pnpm map:dev` running, *Save* writes `prototypes/map-viewer/presets/<name>.json`. Commit those files to share a look with the team; *Load* reads them.
- **Export / import:** download the settings as a file or load one, e.g. to send over chat. Works without the dev server.

Every loaded or imported value is checked against the setting's allowed range or options; anything invalid falls back to the default.

### Adding a new option
Add a key to `Settings`, a default to `DEFAULT_SETTINGS` and a control to `CONTROL_GROUPS` in `prototypes/map-viewer/src/lab/settings.ts`, apply it in `labLayers.ts`, and add the label to `locales/en.json` and `locales/cs.json`. The panel, saving and validation pick it up automatically; a test fails if a label is missing.

### Player colours
The game should feel playful, active and encouraging. What the colour choices rest on:

- **Clear, bright colours, used sparingly.** People rate saturated, bright colours as more pleasant and more activating ([Wilms and Oberfeld 2018](https://link.springer.com/article/10.1007%2Fs00426-017-0880-8)), but on maps strong colours work best in small areas on a quiet ground ([Ordnance Survey](https://docs.os.uk/more-than-maps/geographic-data-visualisation/guide-to-cartography/colour)). Two earlier tries failed on this: pale pastels over near-black turned to mud, and bright solid fills for 30 players became a patchwork with no focus. Colour alone is not proven to change how a game feels: a small study of 21 teenagers playing a mobile game [found no overall effect](https://arxiv.org/pdf/2402.19064).
- **One focus.** Only your land and your trade routes are strong. Rivals are a tint with a coloured border, other routes are faint, small streets appear when you zoom in, and some land is left unclaimed.
- **Warm for you, cool for rivals.** In the same 2018 study arousal rose from blue and green to red. Orange belongs only to you, so your land is found at a glance. Rivals closer than 24° to your hue on the colour wheel are skipped.
- **Few colours.** Maps get hard to read with too many colours ([Ordnance Survey](https://docs.os.uk/more-than-maps/geographic-data-visualisation/guide-to-cartography/colour)). With fewer rival colours than rivals, players share colours, and the lab picks them so that touching territories differ whenever there are enough colours.
- **Not colour alone.** Your area also has a thicker border, for players who see colours differently.

Strength, brightness and hue are changed in OKLCH, a colour space where equal steps look roughly equal, and colours a screen can't show are softened until they fit. Your own fixed colour is never changed by these sliders. The conversion is in `src/lab/oklch.ts`. Extra players beyond a palette get hues spread around the wheel.

The *pastel* palette stays the default, so older presets look the same.
