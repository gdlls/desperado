# Changelog

The changes of each Soulshale release for players and server owners; the GitHub release of a
version shows its section.

## 0.1.0-beta.15

### New

- Update without a kick: `/soul restart update [<seconds> [<reason>]]` switches to a new program
  file placed next to the current one as `<program>.new`; players stay connected and only see a
  short pause (Linux).
- Update notice: the console says when a newer Soulshale version is out (`[updates] check`, on by
  default; only the public release list is read). Optional automatic download
  (`[updates] auto-update`, off by default): the new version is verified against its checksum,
  placed as `<program>.new` and used on the next start or with `/soul restart update`. The
  program keeps its file name, the previous one stays as `<program>.old`, and a new version that
  does not start falls back to the old one.
- Clearer console: start, plugins, logins, saving and the stop are marked in colour, also in
  Pterodactyl's console. `logs/latest.log` stays plain text.

### Server and plugins

- Paper and Spigot plugins: the Bukkit layer 0.1.24. Many more events and values match Paper
  (damage with armour and enchantment protection, knockback, deaths and drops, teleports,
  inventories, weather, recipes, player data and more).
- Plugins are faster: calls between the server and the plugin layer are much cheaper (with
  twelve common plugins and 40 players about 20 % less CPU).
- Plugins can add their own entries to every registry and change existing ones.
- Network plugins work as on Paper: ViaVersion, ViaBackwards, ViaRewind, PacketEvents, GrimAC,
  LibsDisguises, TAB, Geyser with Floodgate, ProtocolLib for 26.3 and the plugins built on it,
  Orebfuscator, InteractiveChat, AuthMe and more.
- TAB no longer disconnects players who join while the server is busy.
- Iris: existing Iris worlds open again, no more errors when chunks load, structures such as
  desert pyramids and ocean monuments are placed correctly, and the Vector API is turned on by
  itself when Iris is installed and the CPU supports it well (`[jvm] vector-api`). JVM options in
  `options` may now be written as on a java command line.
- Warnings about plugin tasks that stop the worlds name the plugin and the task and are summed
  up every 30 seconds instead of repeated.

### Pterodactyl

- Re-import the egg. Settings in the panel are now empty by default, so `server.properties` and
  `soulshale.toml` decide; a value set in the panel still wins. At start, the console names every
  panel value that replaces a different value from the files. On existing servers, clear the
  panel variables you want the files to decide.
- Bedrock 1.26.60 and newer can join on the same port number as Java; the Bedrock port can also
  be set on its own. Bedrock and voice chat on the game port are reported if they collide.

### Performance

- Many players spread out: players who log in far apart no longer wait for their chunks behind
  other work, and background work makes room for the game tick at once (500 spread players:
  about 79 to 58 ms per tick on 4 cores).

### Fixes

- Shulkers no longer despawn when players are far away; the witch and cat of swamp huts and the
  drowned of ocean ruins stay.
- Respawning the Ender Dragon no longer blows up the pillars, end crystals placed by players
  keep their identity, and fire from end crystals faces the right way.
- Dismounting horses picks the same side as Vanilla, and players can no longer move into a boat
  from above.
- Sculk sensors, shriekers and the warden behave as in Vanilla in Ancient Cities; thrown
  projectiles trigger sensors in the same tick as in Vanilla.

## 0.1.0-beta.14

### New

- Built-in proximity voice chat for players with the Simple Voice Chat mod: groups (also with a
  password), whispering, range per world, encrypted voice packets. Off by default (it needs an
  extra UDP port); turn it on in `[voice]` of `soulshale.toml` and check it with `/soul voice`.
  Vanished players are only heard by those who may see them. Plugins get events when a player
  connects, disconnects and speaks.
- `/soul trim`: removes chunks nobody really used (generated but hardly visited), with a preview
  and a confirmation. Chunks where players built, stayed or filled chests, named or tamed
  animals and the area around spawn, beds and portals are always kept. Trimmed chunks go to a
  trash first and come back with `/soul trim undo`.
- `/soul schedule`: planned restarts, backups, announcements and commands (`[schedule]` in
  `soulshale.toml`; daily times, weekdays, intervals or cron lines), with a countdown before a
  restart and commands to list, add, run, skip and pause tasks.
- `/soul fork`: a test copy of a running world in seconds, with the same seed and generator,
  optionally in creative mode; teleport into it, reset or delete it with one click. Backups skip
  forks.
- `generator-settings` in `server.properties` works for new flat worlds as in Vanilla (for
  example a void world).
- Worlds in Soulshale's own format get a short `README-SOULSHALE.txt` that explains how to
  export them for Vanilla, Paper or Spigot.

### Server and plugins

- Paper and Spigot plugins: the Bukkit layer 0.1.23. Many more Paper API methods work (item and
  block properties, registry tags, enchantments, potion effects, mob states of foxes, pandas,
  wolves, bees, the wither and more, game rule and effect values, loom and stonecutter menus),
  many values and events now match Paper, Vanilla commands are checked with the
  `minecraft.command.*` permissions like on Paper, listeners a plugin registers while the
  server runs get their events, and chat, command and click handlers can read the world.
- Plugin messages keep their colours in the console, as on Paper.
- NoCheatPlus works again: its checks no longer fail and it catches cheats as on Paper.
- Broken `bukkit.yml`, `spigot.yml` or Paper configuration files are reported with file, line
  and column instead of being ignored silently; the server then uses the defaults.
- Iris and other world generator plugins pre-generate faster (about 6 %).
- Player commands such as `/clear`, `/give` or `/effect` reach players in another dimension at
  once.

### Performance

- The tile mode (natural spawning and random ticks of a world spread over several cores) is now
  on in the default `paper` profile. It helps servers with many players spread out, costs
  nothing on a single core or when players are close together, and keeps mob caps as without
  it. The `vanilla` profile keeps Vanilla's exact order.
- Chunks are sent to players on several cores when many players are online; every player gets
  the same packets in the same order as before.

### Fixes

- A player who steps over a hole keeps falling on the server as in Vanilla, so items are picked
  up in the same tick as in Vanilla.
- Items dropped while moving fly from where the player was when they were dropped.
- Deleted or damaged world files and settings are handled more gracefully: a missing
  `level.dat` gives a warning, a broken `server.properties` is kept as a backup, and leftover
  empty dimension folders are removed.

## 0.1.0-beta.13

### Server and plugins

- Paper and Spigot plugins: the Bukkit layer 0.1.22. Iris worlds keep their own seed after a
  restart, Iris finds the Spigot and Paper settings it looks for, WorldGuard no longer fails on
  lightning, joins, teleports and game mode changes no longer stop every world for a moment,
  and plugins loaded while the server runs answer their commands at once.
- A failing world generator of a plugin no longer stops the server: only that world generates
  no new chunks until the next start, nothing half-generated is saved, its saved chunks still
  load and the other worlds go on. Operators get a message in game, the plugin shows red in
  `/plugins`, and players in that world get a short notice.
- Multiverse and other plugins get the Nether's and the End's own spawn instead of the
  overworld's.
- Faster start with Paper and Spigot plugins in small containers: the layer's class cache is
  now written with much less free memory (about 2.5 s faster with nine common plugins in a
  1.5 GiB container); with very little memory a partial cache is written.
- Every `/soulshale plugins` command answers: `load`, `enable`, `disable` and `reload` confirm
  what they start and report the result with the plugin's version, and `load` without a file
  lists the jars to pick. `/soulshale` commands that answer later now answer over RCON too.
- Deleting `soulshale.toml` no longer makes Soulshale treat its own folder as a Spigot server:
  it writes the default file, and the Nether and the End stay where they are.
- Windows: `/soulshale config set` and `/soulshale tunnel on` can change `soulshale.toml`
  again (they failed with "access denied").

## 0.1.0-beta.12

### Server and plugins

- A vanished player (`/soulshale vanish`) gives itself away nowhere in the world any more, in
  every game mode: mobs ignore it, it triggers no pressure plates, tripwires, sculk or turtle
  eggs, does not count for sleeping, pushes and picks up nothing, projectiles pass through it,
  it opens containers silently, and its sounds, death and advancement messages reach only
  players who see vanished players. `@a`, `@p` and the other selectors of players who do not
  see it skip it.
- Backups store only what changed: every backup is still a complete snapshot, but files that did
  not change since an earlier backup, such as most region files, are stored once
  (`backup.format = "incremental"`, the new default; `"zip"` keeps one archive per backup).
  Rotation (`backup.keep`) deletes only data no remaining backup needs.
- `/soulshale backup restore <backup>` restores a backup at the next start after a
  confirmation, keeping the current worlds as a backup first; `soulshale backup restore` does
  it from the command line, in place or into a new folder. `/soulshale backup export` and
  `soulshale backup export` write a backup as one zip archive.
- Backups can be copied to S3-compatible storage (AWS S3, MinIO, Backblaze B2, Cloudflare R2) in
  the background after each backup (`backup.remote`).
- Built-in lag finder: `/soulshale lag` (also `/soul lag`) measures for a few seconds which
  chunks, entity types, hoppers, redstone and other blocks, worlds and plugins take the tick
  time, ranked with milliseconds per tick and share of the tick. A click on a chunk teleports
  there, every ranking has pages, and nothing is measured while it is not running.
- Play with friends without port forwarding: `/soulshale tunnel on` connects the server to the
  default public relay, and friends join the address `/soulshale tunnel` shows (a click copies
  it). The address stays the same, `/soulshale tunnel name <name>` picks an own one, and
  `tunnel.relay` points the server at an own relay. Players keep their real addresses for bans
  and the whitelist; off, nothing runs.
- The tunnel picks the best relay by itself: when the relay address stands for several relays,
  the server measures the way to each and how busy it is, connects to the best one with room and
  moves to the next one when its relay is down or full; `tunnel.relay-pin` keeps it on one relay.
  `/soulshale tunnel` shows the relay in use, and says clearly when a relay gives generated
  names only (with a button back to the generated name).
- A built-in block log to undo griefing, like CoreProtect but without a plugin or database:
  `/soulshale inspect` shows who changed a block and when, `/soulshale blocklog lookup` searches
  by player, time, radius, action and block, and `/soulshale rollback` and `restore` undo and
  redo changes after a preview, without stalling the server. It records blocks players break,
  place and change, container items, sign texts, explosions, fire, flowing water and lava,
  pistons and mobs, and keeps entries 30 days. On in every profile but `vanilla` and
  `technical` (`blocklog.enabled`).
- Updates and restarts without kicking anyone: on Linux, `/soulshale restart` (`/soul restart`)
  keeps the players connected (`restart.keep-players`, on by default). The server saves, starts
  its program again in the same process (a new binary at the same path, or one placed next to
  it as `<name>.new`) and hands it the connections; the players only see the world reload for a
  moment. Plugins are disabled and loaded again as in a normal restart. Elsewhere the server
  exits with `restart.exit-code` as before.
- Weak hardware no longer caps view distance, chunk work or mobs while the server has time to
  spare: it only lowers the packet compression level and turns on the overload regulator, which
  sheds load while ticks are slow and gives it back afterwards. The fixed caps are now a setting
  for small machines: `performance.hardware.fixed-savings = true` (off by default).
- Paper and Spigot plugins: the Bukkit layer 0.1.21. Plugins receive many more of the events
  Paper fires (item pickups, statistics, landing, pose changes, attack cooldown resets,
  projectile launches, block drops, login checks, the old synchronous chat events and closing
  the own inventory), almost every remaining Paper API method is implemented, many methods
  return the same values as on Paper, entities that are gone or read from another thread no
  longer throw errors, and the player inventory has the body and saddle slots. Iris works:
  `iris create` is faster than on Paper and no longer hangs the server.
- A sleeping server: an empty, paused server sleeps after 30 minutes without players and uses
  almost no memory or CPU; the first player to join wakes it within about a second
  (`performance.sleep`; plugins keep it awake unless `with-plugins` is set).
- Install with one line on Linux: `scripts/install.sh` downloads and checks the release,
  installs it to `/opt/soulshale` with a system user and a systemd service; run it again to
  update.
- The server answers the server list right after a start with a new world, before the spawn
  is ready, and starts faster with plugins.

### Performance and memory

- New chunks generate faster, most of all on ARM (about 6 % on a Raspberry Pi Zero 2 W),
  with the same terrain as Vanilla.
- Less memory with one player (Linux) thanks to a tuned memory allocator.
- Many spread-out players cost less: `performance.spawning.skip-out-of-reach` skips spawn
  attempts players can never reach (on in the `paper`, `performance` and `crowd` profiles).
- Creating a world through a plugin stops the other worlds for a much shorter time.

### Gameplay

- Getting off a boat, horse or donkey puts the player where Vanilla does, and players arriving
  through a Nether portal stand in its middle.
- Tamed wolves show their full health at once, Endermen spawn in the End again as in Vanilla,
  the Ender Dragon no longer pushes players away while it sits, and Endermen get angry only
  after being looked at for a moment, with the eye height of a sneaking player.

### Downloads

- The Linux and macOS archives are now `.tar.xz` instead of `.tar.gz` and much smaller (Linux
  x86_64 about 24 MB instead of 62 MB, Linux ARM64 14 instead of 38, macOS 11–13 instead of
  19–20); unpack them with `tar -xf`. The Windows zip is packed a little tighter. The programs
  inside are the same and just as fast.

## 0.1.0-beta.11

### Server and plugins

- A vanished player can no longer be found by players who do not see it: it is missing from
  `/list`, name suggestions, player names in commands such as `/msg` and `/soulshale ping`, and
  the locator bar.
- `/soulshale pregen start` pregenerates the chunks of a square or circle around a position,
  the spawn or the whole world border, with the radius in blocks or chunks. It shows the chunks
  and the disk space they will take before `/soulshale pregen confirm` starts it, skips chunks
  that exist without loading them, and reports chunks per second, time left and disk space used
  to its starter and the console; `status` has buttons to pause, continue and cancel. Memory
  stays flat and players do not lag. `pregen.idle` (off by default) pregenerates around the
  spawn while nobody is online.
- `/soulshale config` views and changes every setting of `soulshale.toml` in game and in the
  console: browse the sections with each value and where it comes from, `get`, `set`, `reset`
  and `search` keys, with tab completion for keys and values. Changes are written into the file
  with its comments kept and apply at once, or after a restart where the setting needs one.
- Paper and Spigot plugins: the Bukkit layer 0.1.20. The Java side needs about 80 MiB less
  memory and its default heap leaves room below a container's memory limit, Typewriter, GSit,
  GrimAC and HoloMobHealth work better, Simple Voice Chat hears players by their current
  position, WorldEdit brushes place their blocks, tab completion of plugin commands (for
  example WorldGuard's) no longer fails, and small servers no longer run out of memory while
  the layer writes its class cache. Benchmark plugins such as VoxelBench run all their tests:
  tick start and end events with real tick times, menus that switch, teleports between worlds
  and primed TNT behave like on Paper.
- Portals can run a command of `soulshale-proxy` instead of travelling, for example a lobby
  portal that takes each player to their own world: `portals.proxy-command` on the server and
  `server-commands` in `proxy.toml`.
- Spawn eggs spawn any entity type their `entity_data` names.
- `/soulshale` and its commands share one clear, coloured style.
- `/version` thanks the community that helped build Soulshale.
- One download for every platform: a zip with the server binaries of all platforms.

### Performance and memory

- The Linux x86-64 builds (release archives and Docker image) use the jemalloc allocator instead
  of mimalloc: about 15-35 MiB less memory with players online at the same or better tick and
  chunk generation speed. Its options can be changed with `_RJEM_MALLOC_CONF`.
- Sleep mode for empty servers (Linux and other Unix systems, on by default): after 30 minutes
  without players (`performance.sleep.after`, `"disabled"` turns it off) a paused empty server
  saves everything and shrinks to a small listener of a few MiB in the same process. It still
  answers the server list, and the first player who joins (or a console command) wakes it in
  about a second; the login simply waits. RCON, Query, the Bedrock frontend and plugins keep the
  server awake (`performance.sleep.with-plugins` lets it sleep with plugins). The startup log
  says whether and when the server sleeps, or why not.

### Gameplay

- Players no longer fall into the void or end up inside the terrain when they fly (elytra,
  riptide) faster than their chunks arrive: a player is held in place until the chunk ahead was
  sent. The setting `movement.unsent-chunk-check` is on in every profile but `vanilla` and
  `technical`.
- Falling into the void kills the player like in Vanilla instead of kicking them for flying.
- The Ender Dragon behaves like in Vanilla when it is killed from another dimension and when it
  spawns, and players who change dimension no longer see stale entities.
- Worlds with large structures or broken generation steps no longer stop generating chunks, and
  flat worlds with non-solid layers start again.
- On weak hardware Soulshale detects the machine at startup and adapts its defaults.

### Proxy

- Personal worlds: owners delete their world with `/world delete` after a confirmation, and
  `[worlds] max-changes-per-hour` limits how often a player may create and delete worlds
  (off by default), with a warning before the limit is reached.
- `soulshale-proxy` upgrades without disconnecting players (`proxy upgrade`).
- `/world` and `/lobby` have a full command tree with tab completion and coloured answers.
- Proxy admins (`admins` in `proxy.toml`, off by default): they join every personal world
  without an invite, follow any player with `/world follow <player>` as an unseen spectator,
  are operators on the Soulshale servers behind the proxy while they play there (not saved in
  `ops.json`), and their `/soulshale vanish` holds on every server, also set from the proxy
  console with `vanish <player>` while they are offline. Vanished admins are left out of the
  proxy's server list, `glist` and player lists too.

## 0.1.0-beta.10

Minecraft Java Edition 26.3.

### Server and plugins

- Paper and Spigot plugins: the Bukkit layer 0.1.17. Plugins receive many more events (blocks,
  entities, players, connections, worlds and chunks), and more of the Paper API works, such as
  launching projectiles, warden anger, mob and armor stand properties, fishing hooks, leads,
  villager trading menus, minecart speeds and more world and chunk calls. EssentialsX no longer
  falls back to its mode for server internals at start; Quests, Duels, BetterHud,
  InteractionVisualizer and Emotecraft now run.
- The server no longer crashes (exit code 139) at the first command after the Bukkit layer
  wrote its class cache, for example `/chunky center`. `dispatchCommand` runs Vanilla
  commands at once like Paper, and SCore, HoloMobHealth, QualityArmory, ajLeaderboards and
  Geyser as a plugin work better with the network stack.
- A plugin that crashed the server no longer stops the next start: the server starts and loads
  it again. Only when it crashed the last two runs in a row within ten minutes does one start go
  without it, shown red in `/plugins`. `plugins.skip-crashed = true` still skips a crashed
  plugin until its library changes.
- `/plugins` lists plugins that failed to load (missing dependency, wrong plugin API, pin
  mismatch) in red, with the reason on hover.

### Performance and memory

- Chunks load around flying and fast players as fast as before 0.1.0-beta.8 again, nearest
  first: `performance.chunks.player-max-send-rate` and `player-max-load-rate` are now
  `"disabled"` in every profile. Their limits made chunks appear in rows at the edge of the view
  and fall behind a fast player; set a value to throttle fast flights again.

### Proxy

- Personal worlds (`[worlds]`, off by default): every player can get a server of their own with
  `/world`, created from a template, started when somebody joins and stopped when empty. Owners
  invite friends (`/world invite`, `/world join`), change the difficulty and go back with
  `/lobby`; limits for running and total worlds and deletion of unused worlds are configurable.

## 0.1.0-beta.9

Minecraft Java Edition 26.3.

### Server and plugins

- Paper and Spigot plugins: the Bukkit layer 0.1.14. More plugins start and run without
  errors, among them GSit, ClearLag, InvSee and vanish plugins; more of the Paper API works,
  such as entity and mob properties, spawn categories, attribute defaults, menus of workstations
  without their block and per-world view and simulation distance. Asynchronous plugin tasks that
  touch the world no longer fail with thread errors, and what plugins print to `System.out` and
  `System.err` appears in the log.
- Faster start with Paper and Spigot plugins: the Bukkit layer keeps its prepared classes in a
  cache, so later starts skip that work.
- New command `/soulshale plugins reload` loads all Paper and Spigot plugins anew while players
  stay online, without leaving old classes in memory; `/soulshale plugins reload <plugin>`,
  `disable`, `enable` and `load` manage single plugins.
- BungeeCord and Waterfall: the server accepts BungeeCord forwarding (new keys
  `proxy.bungeecord` and `proxy.bungeeguard-tokens`, which replace the BungeeGuard plugin), and
  plugins can talk to the proxy over the `BungeeCord` plugin channel. Settings from `spigot.yml`
  and BungeeGuard are taken over on migration.
- The console log is also written to `logs/latest.log` like Vanilla (new key `logging.file`, on);
  the previous file is kept compressed as `.log.gz`.
- Play times: the server keeps when a player first and last joined like Bukkit and Paper do, so
  plugins such as EssentialsX know who joins for the first time, and worlds moved from Paper
  keep these times.
- Plugin chat formats: a chat line a plugin formats is shown exactly as the plugin wrote it,
  like on Paper, and the message stays signed.
- Plugins can read blocks and chunks reliably inside events that fire while a world ticks, such
  as a mob spawn or a chunk load.
- Plugin API: play times of players, whole plugin-formatted chat lines, per-world view and
  simulation distance, entity type and attribute facts, menu data slots and anvil fields.

## 0.1.0-beta.8

Minecraft Java Edition 26.3.

### Gameplay

- More behaviour that aims to match Vanilla 26.3, checked tick by tick against Vanilla:
  - Falling blocks enter portals right after their move like Vanilla. Sand and gravel can be
    duplicated through end portals in the `vanilla` profile (new key
    `exploits.gravity-block-duplication`, off in the `paper` profile).
  - Vehicle movement is checked like Vanilla: a steered boat or mount can no longer be moved
    into blocks.
  - Players floating in the air, or steering a vehicle through it, longer than Vanilla allows are
    kicked unless `allow-flight` is on (new key `movement.flying-kick`).
- Entities are no longer lost when they wander into a chunk that is being unloaded, when a
  periodic save runs before a chunk's entities are loaded, or when the server stops while
  players travel between dimensions; a plugin's keep-inventory choice at death is saved.
- New keys `commands.count-refused-commands` (commands refused for a broken signature count as
  command spam) and `commands.book-resolution-for-everyone` (off in the `paper` profile: written
  books fill in names, scores and selectors only for operators).

### Performance and memory

- Faster start of new worlds: stronghold positions are searched in the background at a lower
  priority, the first chunks never wait for them, and they are kept in the world folder so later
  starts do not search again.
- `paper` and `performance` profiles: players flying fast get their chunks at a steady pace like
  on Paper (new keys `performance.chunks.player-max-send-rate`, 75 chunks/s, and
  `player-max-load-rate`, 100 chunks/s), so fast flights cost the server less.
- Plugin chunk requests (Paper's `getChunkAtAsync`) load and generate in the server's parallel
  chunk pipeline, and chunks that do not exist yet are answered at once.

### Server and plugins

- Paper and Spigot plugins: the Bukkit layer 0.1.13, the first one on the new plugin API 2.0.
  Many more plugins start and run without errors, among them plugins with menus and custom GUIs,
  recipes, advancements, the main scoreboard, Paper dialogs, maps, loot tables and raids, Paper's
  Brigadier command API, cooldowns, resource packs, tab list names and mob goals. Old plugins
  written for Minecraft 1.8 to 1.12 load with their old block and item names, and ViaVersion,
  ViaBackwards and ViaRewind let older clients join.
- Chunky and other pregenerators: pregeneration keeps running on an empty server with the
  default `pause-when-empty-seconds`.
- Plugin API 2.0 (`soulshale-plugin` 2.0, with examples and guides): menus with containers
  shared by all viewers, runtime recipes, advancements, the main scoreboard, dialogs, maps that
  plugins draw themselves, loot tables, raids, natural block breaks and drops, redstone signals,
  bone meal, lightning, entity actions (a creeper's explosion, shearing, villager trades and
  more), mob goals with path finding, asynchronous chunk requests and what only one player
  sees: hidden entities, fake blocks, signs and equipment, cooldowns, resource packs and tab list
  names. Plugins built for API 1.x keep working.
- Plugins can read blocks, light and chunks while a mob spawns or a projectile is launched, and
  the block entities of a chunk that just loaded.
- Console: Tab completes commands and their arguments, including plugin commands; a second Tab
  lists all candidates.
- A player who closes the connection normally is no longer logged as a warning; early
  disconnects are logged as one short line.

### Security

- Network limits against connection floods and slow clients, with new keys in `security`:
  `write-timeout` closes connections that stop reading (30 seconds),
  `max-pending-connections` caps connections that have not finished logging in (256),
  `max-new-connections-per-ip` throttles new connections per address (40 in 10 seconds) and
  `max-inbound-bytes-per-second` limits what one client may send. RCON and Query get limits per
  address, and the server warns at startup when `allow-direct-connections` runs without online
  mode.
- Proxy: only addresses in the new key `haproxy-trusted` (default: loopback and private
  networks) may send the HAProxy PROXY protocol header, and logins are throttled per address
  group.
- Text rendering is limited in size, so nested translated messages can no longer make the
  server render huge texts.
- Plugin libraries are copied under their checksum and replaced when they were changed; the Java
  runtime and the Bukkit layer that the server downloads are checked by SHA-256, and the new key
  `plugins.bukkit.pins` limits which Paper and Spigot plugin jars may start the layer.
- Secrets such as the Velocity forwarding secret are redacted in the log; new config files that
  hold secrets are readable only by their owner, and a warning names such files that every user
  can read.
- Bedrock: tighter limits against floods and oversized packets, stricter login checks, and
  Bedrock names can no longer collide with Java names or with players already online.
- Release files come with build provenance attestations, and the checksums file and the Docker
  image are signed with cosign.

## 0.1.0-beta.7

Minecraft Java Edition 26.3.

### Gameplay

- More behaviour that aims to match Vanilla 26.3, checked tick by tick against Vanilla:
  - Day, night and sky darkness are read from the environment attributes of the dimension,
    biome, timelines and weather, so data packs that change them work (burning monsters, bees,
    beds, respawn anchors, raids, village sieges, patrols and more).
  - Weather in every dimension that can have it, including data pack dimensions, with one
    shared weather state like Vanilla.
  - Mobs with `waypoint_transmit_range` show up on the locator bar; locator bar icons follow
    team changes like Vanilla.
  - Mob riding positions and baby sizes are read from Vanilla's data; items, armor stands,
    experience orbs and mobs collide with shulkers and boats; fixes for camels, happy ghasts,
    the wither, shulkers and the ender dragon.
  - Shearing, brushing, gifting and other interaction loot tables get the tool and the
    interacting entity; a player's eye height follows pose and scale.
  - Horses show their real maximum health, spectators are invisible to players who may not see
    them, flying resets the fall distance, powder snow slows and freezes players (with
    snowflakes) and bamboo's offset counts for collisions.
  - Thrown tridents keep their damage and honour `NoGravity`.
- Fixes found in a security sweep: hoppers no longer copy items out of chest minecarts and chest
  boats, result slots no longer lose items on right click or throw, spawn protection also covers
  item frames, paintings, armor stands, projectiles and burning players, an open menu closes on
  a dimension change, and an `ops.json` entry without a readable level gets level 0 like
  Vanilla.
- `/seed` shows the real seed of worlds created with a random seed.
- The short command alias is now `/soul` (`/ss` is removed).

### Performance and memory

- Chunks reach players faster: a chunk is sent once its light is complete, so no light
  updates follow it; slow connections are no longer flooded (the nearest chunks go first) and
  get stronger compression automatically (new key `network.compression-level`, default
  `auto`). Outside the `vanilla` profile players get at least
  `performance.chunks.min-chunks-per-tick` chunks per tick and `performance.chunks.fast-view-fill`
  sends a chunk as soon as it is full.
- Fast flights cost the world thread less: replaced chunk versions are freed and generated
  blocks are packed in background jobs.
- Less memory after flights: chunk packets of unloaded chunks are dropped, and loaded chunks are
  compacted while generation is idle.
- `paper` and `performance` profiles: no natural mob spawning around players faster than
  `performance.spawning.fast-player-speed` (16 blocks/s); a player stays "fast" for 10 seconds
  after slowing down.
- Faster first start: only the inner server jar is downloaded and the Vanilla data pack is
  extracted in memory by several threads; worlds build their terrain generators only when they
  are needed, which helps a lot on weak hardware.
- An empty server keeps what a join needs for 5 minutes after a server-list ping, and health
  checks no longer count as one.

### Server and plugins

- Paper and Spigot plugins: the Bukkit layer 0.1.10. An installed layer older than the one the
  server ships with is now updated at startup (new key `plugins.bukkit.auto-update`, default
  on; turn it off to keep a layer you installed yourself). Chunky and other chunk pregenerators
  work, Multiverse-Inventories can read a leaving player's health, cancelled left clicks (the
  WorldEdit wand) keep the block, and packet-level plugins such as PacketEvents and ViaVersion
  see clients of older versions with the server's version.
- Plugins can send and hold connections in any state (Paper's configuration tasks) and see the
  plugin channels a client registers.
- Plugin ABI: 1.x is frozen at 1.30; ABI 2.0 is defined per area with a generated C header
  (`include/soulshale.h`).
- A plugin that crashed the server stops the next start with an error that names it;
  `plugins.skip-crashed = true` skips it instead (replaces `plugins.safe-mode-after-crash`).
- Worlds round-trip with Vanilla, Paper and Spigot: chunks of Paper and Starlight worlds stored
  without light keep their status, and console and RCON input given during the start runs in
  the first tick.

### Proxy

- Servers can be started on demand when a player joins or switches to them (a shell command,
  the Docker Engine API or an HTTP request) and stopped again after `stop-after-idle` without
  players; see `[servers.<name>.on-demand]` in the proxy documentation.
- More Velocity features: BungeeGuard forwarding, the HAProxy PROXY protocol (v1 and v2), ping
  pass-through, GameSpy4 query, `kick-existing-players`, `prevent-client-proxy-connections`,
  `failover-on-unexpected-server-disconnect`, `&` colour codes in the MOTD and a shutdown kick
  message.

### Clients

- Java 1.21.2 to 26.2 clients that send no tick end are no longer kicked for moving twice in
  one tick; 1.20 and 1.20.1 clients get their player list, boss bars and titles cleared on a
  server switch behind the proxy.
- Bedrock: a break the server denies (for example in spawn protection) puts the block back
  instead of leaving a hole, and sign text and banner patterns survive block updates.
- The per-IP connection limit counts IPv6 addresses by /64.

### Downloads

- Release builds are faster, and the Docker image is built from the same binaries as the
  downloads.
- Pterodactyl: "Latest Minecraft" is always the default image.

## 0.1.0-beta.6

Minecraft Java Edition 26.3.

### Downloads

- Every platform now also gets the bare server binary next to its archive: the Windows `.exe`
  and the Linux and macOS binaries download and start without unpacking.
- The Windows `.exe` is code-signed (publisher: Open Source Developer Hannes Thöne).
- Every release archive, binary and the Docker image (`/licenses/`) carry THIRD-PARTY-LICENSES;
  `soulshale license --third-party` prints it, and the first start writes `LICENSE`, `NOTICE`,
  `THIRD-PARTY-LICENSES` and `README.txt` into the server folder.

### Clients

- Java 1.20 to 26.2 clients (default `multiversion.versions = "all"`): every version from
  1.20.1 to 26.2 was played with the real Minecraft client (walking, building, inventory,
  chests, chat, teleports, Nether portals, death and respawn). Fixed what they found: 1.20.1
  command trees, saddled striders disconnecting 1.20.1 clients, menu titles, advancements and
  entity names on 1.20.1, joins of 1.21.2 to 1.21.10, movement kicks after teleports and
  decorated pot sherds.
- Bedrock: end credits (players are no longer stuck in the End), coordinates and immediate
  respawn from the game rules, firework boosts while gliding, loaded crossbows, unbreakable
  items, can-place-on/can-break, lodestone compasses, mount speed and jumping, the score under
  player names, bundles, block tags, enchantment glint, item models, the locator bar and
  `/tick freeze`.

### Gameplay

- More mob behaviour that aims to match Vanilla 26.3, checked tick by tick against Vanilla:
  temporary invulnerability after damage, boats pushing mobs and colliding with entities,
  wardens, shulkers, skeleton traps, camels, allays, endermen, bees, rabbits, parrots on
  shoulders, happy ghasts, schooling fish, dolphins, pillagers, piglins, the wither and the
  ender dragon, and more.
- Data packs and commands: block transformers (axe, shovel, hoe and custom items), Looting's
  equipment drops, the bow's ammo use and the `minecraft:checkerboard` biome source are read
  from the data; data pack JSON is read in file order.
- Hunger: a lagging player whose moves arrive in one batch now pays the swimming exhaustion
  like on Vanilla.
- Items inside the base of a moving piston collide with it like on Vanilla.

### Performance

- Much higher throughput with 250 and more players spread over the world: light updates no
  longer copy the chunks they write.

### Server and plugins

- Paper and Spigot plugins: the Bukkit layer 0.1.8 supports FastAsyncWorldEdit (block
  entities) and Citizens, GrimAC now detects reach and hitbox cheats like on Paper, and
  plugins can end a player's item use (`clearActiveItem`).
- Plugin ABI 1.27 to 1.30: an anti-cheat API (connection latency through timed transactions,
  client edition, version and brand, the server's own collision queries, player state),
  plugin NPCs (mobs and player NPCs a plugin controls) and packet listeners that run
  concurrently, outside the plugin's lock, and ending a player's item use (1.30). The example
  plugin `examples/anticheat-plugin` shows the anti-cheat API.
- Packet limits sized like Paper's (500 packets per second averaged over 7 s, a queue of 4096
  inbound packets per connection); new keys `security.max-packet-rate`,
  `security.packet-rate-interval` and `security.max-inbound-packets`. A kick for too many
  packets logs which limit it hit.
- Replay viewer (operator tool): viewers watch in creative mode without touching the world
  and control the replay from their hotbar and chest menus (play, pause, speed, seek, follow a
  player, pick a recording).

## 0.1.0-beta.5

Minecraft Java Edition 26.3.

### Clients

- Java 1.20 to 1.20.4 clients can join through the built-in version translation, next to 1.20.5
  and newer. `multiversion.versions` chooses the versions a server accepts (default `"all"`).
  Explosions and item cooldowns are now also shown correctly to 1.20.5 to 1.21.1 clients.
- All 260 play packets of Vanilla 26.3 are sent and handled.
- Bedrock: joins work again (the world is sent in the order the client expects), walking no
  longer rubber-bands, and players who return through a Nether portal leave the loading screen.
  Further gaps closed: attack cooldown, off-hand use, spear stabs, attributes, camera, parrots,
  sleeping, arm swings, elytra flight, eating, entity events and absorption.

### Gameplay

- More behaviour that aims to match Vanilla 26.3, checked tick by tick against Vanilla, in
  several rounds over blocks, mobs and data packs: pistons and minecarts collide exactly like
  Vanilla with moving blocks, passengers tick after their vehicle, plus many fixes in riding,
  pets, combat, villagers, conversions, projectile hits and team pushing.
- Data packs: full loot predicates, more item modifiers and copy functions, the pack filter also
  for recipes, functions and advancements, inline noise settings in dimensions, and tags,
  providers, mob variants and dimension environments read from the packs instead of built in.
- PvP knockback, command parse errors and respawning behave like Vanilla.
- Experimental minecart improvements: in worlds with the `minecart_improvements` feature flag,
  minecarts move with Vanilla's new minecart behaviour.
- Chunks, entities and player data of older Minecraft versions are upgraded when they load.

### Performance

- Overload regulator (`performance.overload`, on in the `performance` and `crowd` profiles):
  while world ticks take too long, the server sheds load step by step (spawn intervals, waking
  inactive mobs, path finding budget, simulation distance) and gives it back once the ticks are
  fast again; under memory pressure the view distance steps down. Explosions are cheaper.
- Faster joins: a warm-up after the start, spawn chunks loaded at login, chunks a player waits
  for are sent between ticks, so the first chunks arrive sooner. `performance.chunks.fast-view-fill`
  (on from the `performance` profile) fills a joining player's view at the pace the client asks for.
- Parallel path finding for mobs in the `performance` profile; cheaper mob ticks in every
  profile without a change in behaviour.
- Redstone: wire cascades skip updates that change nothing and remember their neighbourhoods.
- Less memory: chunks nobody is near are kept packed in memory, Vanilla data and registry tags
  are stored once and more compactly, and memory is handed back more often.
- Faster world generation and light updates for block changes, still bit-exact with Vanilla.
- `performance.chunks.vanilla-feature-order` decorates neighbouring chunks in Vanilla's order
  (on in `vanilla` and `paper`); off, decoration is faster.
- Data-pack functions on big command storage run faster.

### Server and plugins

- Plugin ABI 1.14 to 1.26: batch reads and writes of whole chunk sections (1.26), chunk capture
  for map renderers, registry entry data, entity size and viewers, loading and saving offline
  players' data, persistent data on block entities and nested persistent data, nested event
  handlers, plugin world generators with generator steps, biomes and populators (chosen per
  world, also from `bukkit.yml`), teams and boss bars, weather, statistics, per-player time,
  weather and abilities, Bedrock player facts and forms, and a world overload event.
- Paper and Spigot plugins: fixes for Dynmap, squaremap, Shopkeepers, OpenInv, FancyNpcs,
  Simple Voice Chat, InvSee++ (offline players), NBT-API and Multiverse.
- The first start in a Paper or Spigot server folder takes over its settings, worlds and plugins.
- Operator tools: session recording saves what players did, and the replay viewer
  (`/soulshale replay`) plays a recording again in a world of its own. Both are off by default;
  see [Operator tools](https://docs.soulshale.org/guides/operator-tools).

## 0.1.0-beta.4

Minecraft Java Edition 26.3.

### Profiles

- New servers now start with the `paper` profile: they behave like a default Paper server.
  Set `profile = "vanilla"` in `soulshale.toml` (or `SOULSHALE_PROFILE=vanilla`) for behaviour
  that aims to match Vanilla as exactly as possible. An existing `soulshale.toml` without a
  `profile` gets `profile = "vanilla"` written into it once, so existing servers keep their
  behaviour.
- New `crowd` profile for thousands of players in one place: the `performance` profile plus
  crowd mode (`performance.crowd`), in which far players move less smoothly, each player sees
  only the nearest players and the locator bar updates less often.
- The `performance` profile throttles mob AI: mobs away from players think less often, brain
  sensors scan less often, employed villagers that cannot walk away skip their brain while
  trading, and items resting on the ground tick in full only every few ticks. `vanilla` and
  `paper` keep Vanilla's behaviour.
- The `performance` profile now builds on `paper` (exploit fixes, anti-Xray, Bukkit-style
  commands included), spawns per mob category at its own interval and uses a simulation
  distance of 8.

### Gameplay

- Enchantments are read from Vanilla's data, with their world effects: tick and
  location_changed effects, mob summons, team joins, hit_block on digging and conditional
  projectile_spawned effects.
- Console command feedback and errors are logged as `System chat: <text>` like Vanilla, and
  `execute in` from the console continues at once.
- Light is updated in chunks that a neighbour's features (trees and other decorations) write
  into, so the light is right where features cross chunk borders.
- More behaviour checked tick by tick against Vanilla 26.3, with fixes: commands, trading,
  block entities, menus, maps and item frames, horses, bees, foxes, pandas, pistons,
  collisions, points of interest and minecarts.
- A player whose spectator camera changes sees the right entities again.

### Performance

- The server starts much faster: terrain generators are built in the background, data is
  loaded in parallel and the initial spawn search works again.
- Less memory: cached chunk packets are kept compressed only, idle buffers and per-load
  leftovers are returned when the server is empty, scheduled ticks and structure templates
  are stored more compactly, advancements are read only while players are online, and the
  allocator gives memory back on every thread; the low-memory allocator options are built
  into every binary, not only into the Docker image.
- Faster world generation and light (ore veins, sky light, reused job buffers that are
  freed when idle), still bit-exact with Vanilla.
- Mobs in large numbers cost less: faster crowd queries and path searches, tick-exact.
- Crowds of players cost less: player collisions, pressure plates and entity visibility are
  worked out in parallel, with the same packets as on one thread; one copy less per network
  batch, and `performance.threads.network = 0` now means one thread per two cores.

### Server and plugins

- Paper and Spigot plugins: the Bukkit layer 0.1.3 runs more plugins (Folia schedulers, the
  Log4j console, creating and unloading worlds, many more API methods, the help map) and needs
  less memory (a Java heap that shrinks while the server is idle); the first joins after the
  start are faster.
- Bedrock: when a client rejects a packet, the server now logs which one before the connection
  closes, so join problems can be traced.
- Docker: `latest` now follows the newest release.
- The repository is ready for contributors: contributing guide, security policy, code of
  conduct, issue and pull request templates.

## 0.1.0-beta.3

Minecraft Java Edition 26.3.

### Gameplay

- Mobs much closer to Vanilla 26.3: zombies and their reinforcements, skeletons, endermen,
  charged creepers, creakings, the wither, the warden, breezes, striders, happy ghasts,
  guardians, bats, raiders, ravagers, hoglins and piglins; leashes, tempting, panic, shoulder
  riding, babies with their own size, mob riders steering their mounts, zombie horsemen.
- Combat: melee and projectile hits on every entity, sweeping, spear stab and Lunge, critical
  hits like Vanilla, end crystals hit by projectiles and melee, death messages with entity names.
- Items: patched and normalised item components, spawn eggs with entity data, tridents,
  throwables, firework rockets, debug stick, locks matching custom data, enchantments on mob
  equipment drops, item entities and stuck arrows like Vanilla.
- Blocks: mining, block physics, dispensers, spawners, copper chests, sculk, berries, beacons,
  cauldrons and more; block contact of orbs, TNT, minecarts and boats; boats in bubble columns.
- Fluids, light and world generation checked against Vanilla over many seeds, with fixes.
- Advancements: effect sources, explosion causes, location, player and item predicates.
- Death: the cursor stack, crafting grid and open menu drop like Vanilla.

### Performance

- Faster world generation (SIMD noise, shared aquifer cells, faster ores and features), still
  bit-exact with Vanilla, and a faster chunk pipeline; the shared world generation caches stay
  within a memory bound.
- Crowds of players and mobs cost less: connections are written once per tick, effects and
  advancement checks run in parallel, cheaper collisions, pushes and entity queries, faster
  locator bar and entity tracking.
- Faster spawning and random ticks; tile region mode is on in the `performance` profile.
- Compute workers run at a lower priority by default, so the tick thread comes first; on weak
  hardware the network threads and read cache follow the memory budget.

### Server and plugins

- Paper and Spigot plugins: drop the jars into `plugins/` and start. The server installs the
  Bukkit layer and, if needed, a Java runtime by itself, also in Docker, on Windows and macOS.
- New `/soulshale` (`/vl`) admin command: status, TPS, MSPT, profiler, chunks, entities,
  memory, config reload and connection debug; `/plugins` and `/version` like Paper.
- Console with a line editor, prompt and colours on every terminal; a clear message and a
  console prompt when the EULA is not yet accepted (the Windows window stays open).
- Bans, whitelist and a full server are refused during login like Vanilla.
- `/give` accepts every item component.
- Plugin ABI 1.12: entity network ids, plugin commands registered after load, read-only world
  access in level hooks, explosion and piston block lists.
- Protocol: the remaining packets of Vanilla 26.3, including locator bar waypoints.
- Bedrock: anvil, enchanting, smithing, stonecutter, grindstone, beacon, loom, lectern and mount
  menus, enchantments and potions on items, teams; NetherNet no longer stalls on large batches.
- Older clients: respawn works, new mobs appear as stand-ins, related items are shown.

## 0.1.0-beta.2

Minecraft Java Edition 26.3.

### Gameplay

- Death and respawn like Vanilla: kill credit, death messages, sleeping, beds, respawn anchors
  and spawn points.
- Dispensers build golems and withers, use spawn eggs, buckets, fire charges and more;
  droppers and crafters reach every container; jukeboxes and shelves are containers.
- Many more items and blocks behave like Vanilla: tools, bone meal, wax, buckets, bottles,
  throwables, elytra, totems, tridents, maces, fishing, fireworks, shields, pots and sherds,
  hanging signs, suspicious blocks, waterlogging, sponges, dripleaf, turtle eggs, kelp, coral.
- Block contact for every entity (pressure plates, tripwires, cactus, cobwebs, lily pads) and
  falling block damage; step and fall sounds.
- Mobs: many more mob mechanics tick-exact with Vanilla (egg laying, sheep dyeing, lightning
  conversions, leashes on fences, piglins guarding containers, ominous trial spawners, animal
  sound variants).
- Vehicles carry their passengers through portals; the End dragon fight starts and ends
  correctly; `/kill` and `/summon` work on the dragon and all mobs like Vanilla.
- All advancement triggers and statistics of Minecraft 26.3, with rewards like Vanilla.
- Loot tables: better compatibility, `set_components` and `/loot spawn`.
- Container locks on block entities; custom dimensions from data packs; several independent
  worlds on one server.

### Performance

- World generation about 1.6x faster per core, still bit-exact with Vanilla.
- Faster light updates after block changes and faster chunk delivery while all workers are busy.
- Mob activation range for far-away mobs (configurable), cheaper
  despawn checks and path finding; dense crowds cost less network time.
- Lower memory use: memory is given back while the server is empty, world generation data
  and structure templates load on demand.
- Runs on very weak hardware: respects CPU quotas, one core plays smoothly.
- Linux archives and the Docker image include an x86-64-v3 (AVX2) build that is picked
  automatically on CPUs that support it.
- Optional tile region mode: natural spawning and random ticks on several cores.

### Server and plugins

- Plugin ABI 1.10: many new events (player, entity, block, chunk, world, inventory), entity,
  world, menu, item, scoreboard, boss bar and registry API, packet listeners, custom goals and
  world populators.
- New anti-cheat rule `anticheat.digging.fast-break-check`.
- Proxy: BungeeCord forwarding, `send`/`alert`/`reload` and a console; it tries each server
  once and shows the server's kick reason.
- Bedrock: clients can also join over NetherNet (WebRTC); containers, crafting, block
  entities, sidebar and item names; every connection attempt is logged.
- Older clients: recipe book, stonecutter, advancements and book and container items.
- Safer world storage: full disks and damaged files no longer lose data, world conversion
  can resume.
- Pterodactyl and Pelican: a simple and an advanced egg, one image per Minecraft version.

### Building from source

- The Vanilla data is no longer part of the source: the build downloads Mojang's official
  server jar and extracts the data from it (a JDK is downloaded too if none is installed).

## 0.1.0-beta.1

The first public release, for Minecraft Java Edition 26.3.
