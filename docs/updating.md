# Updating without downtime

On Linux, `/soulshale restart` (also `/soul restart`, the console and `restart.schedule`) keeps
the players connected (`restart.keep-players`, on by default): after the countdown the server
saves like `/stop`, then starts the server program again in the same process and hands it the
players' connections. The new server loads the world, and every player reloads it like after a
server switch behind a proxy: a short pause with a loading screen, no disconnect, and the
player comes back where it was with its inventory and state from the saved player data.

To update the server this way:

1. Put the new binary next to the running one as `<name>.new` (for example `soulshale.new` next
   to `soulshale`), or replace the binary with `mv` (copying over a running binary fails).
   With `<name>.new`, the server first checks that it runs (`<name>.new version`) and then
   moves it over the old one; if it does not run, the old binary starts again.
2. Run `/soulshale restart` (with a countdown) or `/soulshale restart 0` (at once).

What to know:

- The process stays the same: Docker, systemd and panels such as Pterodactyl see no exit, the
  console stays attached. In a container, the binary is the image's: a new image still needs a
  container restart (which disconnects the players).
- Plugins are disabled and loaded again exactly as in a normal restart; a plugin can still
  cancel the restart through its event. Every file and socket the old server or its plugins
  had open is closed, so plugin web servers and the like start again cleanly.
- Players stay connected through Java connections only: Bedrock players and players of an
  in-process client reconnect as after a normal restart. A changed `server-port` or
  `server-ip` applies after a restart with `restart.keep-players=false`.
- The encryption state of the connections passes to the new program in memory only, within the
  same process; it never touches the disk or another process.
- On other systems, after a crash, or with `restart.keep-players=false`, the server exits with
  `restart.exit-code` (75) for a process manager to restart it, as before.
