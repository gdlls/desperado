<p align="center">
  <img src="docs/assets/logo.svg" width="112" alt="Soulshale logo">
</p>

<h1 align="center">Desperado</h1>

<p align="center">
  <b>Vanilla Minecraft. Written in Rust.</b><br>
  A Minecraft: Java Edition server that aims to play exactly like Vanilla, while being fast and light on memory.
</p>

> **Desperado is a fork of [Soulshale](https://github.com/hthoene/soulshale)** by Hannes Thöne,
> under the same Apache-2.0 licence (see [LICENSE](LICENSE) and [NOTICE](NOTICE)). The fork is
> developed at <https://github.com/gdlls/desperado>; it follows Soulshale's releases and adds
> its own correctness fixes, verification tooling and performance work (see `worklog/`). The
> executables and release artifacts are named `desperado*`; everything an existing installation
> or plugin depends on keeps its Soulshale name (the `soulshale-*` crates, `soulshale.toml`, the
> `SOULSHALE_*` environment variables, the `/soulshale` command, the Soulshale world format and
> the plugin ABI). The rest of this page is Soulshale's own documentation and its links
> (website, Discord, test server, Docker Hub) point at upstream.

<p align="center">
  <a href="https://github.com/gdlls/desperado/releases"><img src="https://img.shields.io/github/v/release/gdlls/desperado?include_prereleases&label=release" alt="Release"></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-Apache--2.0-blue" alt="License: Apache 2.0"></a>
  <img src="https://img.shields.io/badge/Minecraft-26.3-62b47a" alt="Minecraft 26.3">
</p>

<p align="center">
  <a href="https://github.com/gdlls/desperado">Source</a> ·
  <a href="https://github.com/hthoene/soulshale">Upstream</a> ·
  <a href="https://soulshale.org">Upstream website</a> ·
  <a href="https://docs.soulshale.org">Upstream documentation</a>
</p>

> **Beta.** Desperado `0.1.0-beta.14` (Soulshale `0.1.0-beta.14`) is a beta. Back up your worlds
> and report problems in the [issues](https://github.com/gdlls/desperado/issues).

## Try it

Join the public test server with Minecraft: Java Edition 26.3 (or any version from 1.20):

```
soulshale.org
```

The test server runs the newest development build, and its world is reset every day.

Or get your own free Soulshale test server at [megapanel.cloud](https://megapanel.cloud).

## What works

- **Minecraft 26.3**, with Vanilla world generation, mobs, redstone, commands and survival.
- **Older Java clients** from 1.20 to 26.2 can join.
- **Bedrock players** can join (built in).
- **Paper and Spigot plugins**: put the jars into `plugins/` (optional, still beta).
- **Native plugins** in Rust or C with a stable API.
- **Vanilla, Paper and Spigot worlds** open as they are.
- **Profiles**: `paper` (default) or `vanilla` for the most exact Vanilla behaviour.
- **Windows, Linux, macOS, Docker and Pterodactyl.** No Java needed.

## How light is it?

| | Soulshale | Paper 26.3 |
|---|---:|---:|
| RAM at idle | **47 MiB** | 1366 MiB |
| RAM with 100 players | **304 MiB** | 3003 MiB |
| Start (existing world) | **0.5 s** | 13.6 s |

All numbers, charts and how they were measured:
[docs.soulshale.org/benchmarks](https://docs.soulshale.org/benchmarks).

### Even on a Raspberry Pi Zero 2 W

[![Soulshale on a Raspberry Pi Zero 2 W](https://img.youtube.com/vi/9KON9IM9CcQ/maxresdefault.jpg)](https://youtu.be/9KON9IM9CcQ)

A test with Soulshale `0.1.0-beta.13` on a Raspberry Pi Zero 2 W (four 1 GHz cores, 512 MB RAM),
Raspberry Pi OS Lite 64-bit, a SanDisk Ultra microSD card and the built-in WiFi. Friends joined
from outside over the internet.

- Started in about **5 seconds** with a new world, limited to 3 of the 4 cores.
- About **155 MiB RAM** with one player.
- **8–11 ms per tick** while playing (50 ms is the limit for 20 ticks per second).

## Get started

**Download** the program for your system from the
[releases](https://github.com/hthoene/soulshale/releases), put it into its own folder and start it.
On the first start, accept the [Minecraft EULA](https://aka.ms/MinecraftEULA).

**Linux and Raspberry Pi (64-bit, systemd), with autostart:**

```sh
curl -fsSL https://raw.githubusercontent.com/hthoene/soulshale/main/scripts/install.sh | sudo sh
```

It installs the newest release into `/opt/soulshale` as a service; run it again to update. Read
[the script](scripts/install.sh) first if you like; `sh install.sh --help` lists its options.

**Docker:**

```sh
docker run -d -p 25565:25565 -v soulshale-data:/data -e SOULSHALE_EULA=true thoenehannes/soulshale
```

Installation, Pterodactyl, configuration and everything else:
[docs.soulshale.org](https://docs.soulshale.org).

## Contributing

Issues and pull requests are welcome; base pull requests on `dev`. See
[CONTRIBUTING.md](CONTRIBUTING.md). Report security problems privately, see
[SECURITY.md](SECURITY.md).

## License

Licensed under the [Apache License, Version 2.0](LICENSE); see
[NOTICE](NOTICE).

Soulshale is not an official Minecraft product and is not approved by or associated with Mojang
or Microsoft. It contains no Minecraft code or assets.
