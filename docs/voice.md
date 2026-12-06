# Voice chat

Soulshale has a built-in proximity voice chat for players with the
[Simple Voice Chat](https://modrinth.com/plugin/simple-voice-chat) mod (2.6 versions, Fabric,
NeoForge, Forge or Quilt). Players hear the players around them, quieter with distance, and can
talk in groups. No server plugin is needed, and the server never decodes audio: it only passes
each player's voice on to the players who should hear it.

## Turn it on

In `soulshale.toml`:

```toml
[voice]
enabled = true
```

Then restart the server and open UDP port **24454** (the default) in the firewall or router, next
to the game's TCP port. Players need the mod; players without it play as usual.

`/soulshale voice` (operators, level 3) shows whether the voice chat runs, its port, the traffic,
and for every player with the mod whether it is connected, turned its voice off, and its group.

## Settings

| Key | Default | What |
|---|---|---|
| `voice.enabled` | `false` | Run the voice chat. |
| `voice.port` | `24454` | UDP port. `-1` uses the game port (UDP and TCP can share a number). |
| `voice.bind-address` | empty | Address to bind. Empty = `server-ip` (all addresses when that is empty), `*` = all addresses. |
| `voice.host` | empty | The address clients send their voice to (`host` or `host:port`). Empty = the address they joined with and `voice.port`. |
| `voice.max-distance` | `48` | How far players are heard, in blocks. |
| `voice.whisper-distance` | `24` | How far whispering players are heard. |
| `voice.groups` | `true` | Players may create and join groups. |
| `voice.codec` | `voip` | Opus mode of the clients: `voip`, `audio` or `restricted-lowdelay`. |
| `voice.mtu` | `1024` | Largest voice packet a client sends, in bytes. |
| `voice.keep-alive` | `1000` | Milliseconds between keep-alives; a client that misses ten is disconnected from the voice chat. |
| `voice.allow-recording` | `true` | Clients may record the voice chat. |
| `voice.spectator-interaction` | `false` | Spectators are heard by the players around them. |

All of them take effect after a restart.

## Who hears whom

- Players hear the players of the same world within `max-distance` (whispering:
  `whisper-distance`). Players in other worlds or dimensions are never heard.
- Spectators are silent unless `spectator-interaction` is on.
- A vanished player (`/soulshale vanish`) is heard only by players who see vanished players, and
  does not show up in the voice chat's player list of the others.
- A player who turned the voice chat off in the mod neither hears nor is heard.
- Groups: a **normal** group talks only inside the group, and its members still hear the players
  around them; an **open** group is also heard by the players around it; an **isolated** group
  hears and is heard only inside. Groups can have a password and disappear when the last member
  leaves.

## Proxies, the tunnel and NAT

The voice runs over UDP, next to the game connection, and the client sends it to the host it
joined unless `voice.host` says otherwise.

- **Behind a proxy** (Velocity, BungeeCord, `soulshale-proxy`): the mod's plugin messages pass the
  proxy, but the voice does not. Either set `voice.host` to an address where the client reaches this
  server's voice port directly, or forward the UDP port on the proxy's machine to this server.
  Several servers behind one proxy each need their own voice port.
- **Through the tunnel** ([tunnel](tunnel.md)): the tunnel carries only the game connection, not
  UDP. Players joining through the tunnel can only use the voice chat when the voice port is
  reachable from the internet and `voice.host` is set to that public address; the server log says
  so at startup.
- **Behind NAT that maps another port**: set `voice.host` to `public-address:public-port`.

## With the Simple Voice Chat plugin

When the Bukkit layer runs the Simple Voice Chat plugin, the plugin serves the mod and the
built-in voice chat stays off, with a line in the log; both never compete for the port.

## Plugins

Native plugins see the built-in voice chat through three events (`soulshale.events` 2.13), each with
the player (`VoiceEvent`):

- `VOICE_CONNECTED` (`event::VoiceConnected`): the player's voice connection is up.
- `VOICE_DISCONNECTED` (`event::VoiceDisconnected`): it is gone (timeout, leave or quit).
- `VOICE_SPEAK` (`event::VoiceSpeak`): the player speaks, once per audio frame (about 50 a
  second), with whether it whispers. Cancelling it drops the frame, so a plugin can mute players.
  The audio itself is not passed.

They run on the voice thread, not on a world: handlers touch no world and should return quickly,
since every frame waits for them. `VOICE_SPEAK` is only built while a handler is subscribed. Plugins
of the Bukkit layer do not see these events: the Simple Voice Chat plugin's own API exists only
when that plugin serves the voice chat itself.

## Security and cost

Every player gets its own random key over the game connection; voice packets are encrypted and
authenticated with it (AES-GCM), and the server only accepts a player's voice from the address that
proved the key. In `online-mode=false` without a proxy that checks identities, anyone may join
under any name, and so speak under it. Each player may send at most 120 voice packets per second
(the mod sends 50).

Off, the voice chat costs nothing. On, one thread handles all voice: it relays packets without
decoding them, writes each sound once and only encrypts it for each listener.
