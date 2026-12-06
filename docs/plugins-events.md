# Events

[Plugin development](plugins.md) › Events

Every event kind has a marker type in `soulshale_plugin::event` (`event::PlayerJoin`,
`event::BlockBreak`, `event::EntityDamage`, ...) and a typed view of its record
(`PlayerJoinEvent`, `PlayerBlockEvent`, `EntityDamageEvent`, ...). Subscribe in `load`:

```rust
load.on::<event::BlockBreak>()
    .priority(Priority::HIGH)
    .ignore_cancelled()
    .handle(|this, ctx, e| {
        if this.protected(e.pos()) {
            e.cancel();
        }
        Ok(())
    })?;
```

- **Priority**: lower runs first (`Priority::LOWEST` ... `Priority::HIGHEST`, any `i32`);
  `Priority::MONITOR` runs last and must not change the event.
- **Cancelling**: `e.cancel()` and `e.set_cancelled(false)` on cancellable kinds;
  `ignore_cancelled()` skips events a handler before cancelled.
- **Changing**: fields a handler may change have setters (`e.set_amount(..)` of a damage,
  `e.set_to(..)` of a move, `e.set_message(..)` of a join message, `e.set_drops(..)`). Item
  stacks of an event are lent for the call (`ItemRef`); copy one with `to_owned()` to keep it.
- **Context**: the handler runs on the owner of the event's subject; `ctx` owns it.
- **Nested events**: by default a handler does not run for an event the plugin's own call
  caused on the same thread; `nested()` lets it.
- **Later**: through the C ABI (`events.subscribe`, `soulshale.events` 2.14) a handler can also
  be added while the plugin is enabled, from any thread; the next event of its kind reaches it.

The kinds cover players (join, leave, login, chat, commands, movement, interaction, items,
deaths, respawns, game modes, advancements, plugin messages, ...), entities (damage, death,
spawn, drops, targets, explosions, taming, breeding, portals, ...), projectiles, vehicles,
blocks (break, place, drops, growth, fluids, fire, pistons, signs, dispensers, ...),
inventories (open, click, drag, close, crafting, anvils, furnaces, hoppers, enchanting,
brewing), worlds (chunks, saves, weather, time, portals, loading and unloading,
pregeneration) and the server's operator tools (maintenance mode, restarts, backups, vanish;
they can also be used through `soulshale.server` 2.2) and the built-in [voice chat](voice.md)
(`event::VoiceConnected`, `event::VoiceDisconnected`, `event::VoiceSpeak`, events 2.13). The crate
documentation of `soulshale_plugin::event` lists every kind with its record.

## Plugin events

Plugins define their own events by name and fire them with data of their own format:

```rust
let kind = load.event_kind("economy:payment")?;
load.on_custom("economy:payment")?.handle(|_, _ctx, e| {
    let data = e.data();
    Ok(())
})?;
// later, in any callback:
let cancelled = ctx.fire(kind, &payload)?;
```

Handlers of a plugin event run on the firing context, so they may touch what it owns.
