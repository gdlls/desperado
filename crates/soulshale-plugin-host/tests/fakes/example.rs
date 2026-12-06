//! The ABI 2 side of the example plugin test's fakes.

#![allow(
    clippy::unwrap_used,
    reason = "test fakes: a failed conversion is a failed test"
)]

mod v2_fakes {
    //! The ABI 2 side of the fakes.

    use std::sync::Mutex;
    use std::sync::atomic::Ordering;

    use soulshale_abi::v2::ItemStack;
    use soulshale_abi::v2::ai::GoalSpec;
    use soulshale_abi::v2::bossbars::BossBarState;
    use soulshale_abi::v2::entities::{AttributeModifier, EffectSpec, SpawnSpec};
    use soulshale_abi::v2::inventories::MenuSpec;
    use soulshale_abi::v2::players::{ParticleSpec, PlayerInfo, SoundSpec};
    use soulshale_abi::v2::{DataValue, Key, Location, Str, Uuid, Value, Vec3, WorldHandle};
    use soulshale_nbt::{Compound, Tag, snbt};
    use soulshale_plugin_host::v2::Error;
    use soulshale_plugin_host::v2::{self, Owned, Subject, keys, persistent};
    use soulshale_plugin_host::{PluginGoal, Text};

    use super::super::{FakeServer, FakeWorld, PLAYER};

    /// The stacks plugins hold, by handle - 1.
    static STACKS: Mutex<Vec<Option<Compound>>> = Mutex::new(Vec::new());

    fn stack_of(stack: ItemStack) -> v2::Result<Compound> {
        let stacks = STACKS.lock().unwrap();
        let index = usize::try_from(stack).unwrap().wrapping_sub(1);
        stacks
            .get(index)
            .cloned()
            .flatten()
            .ok_or_else(|| Error::not_found("no stack"))
    }

    fn edit(stack: ItemStack, f: impl FnOnce(&mut Compound)) -> v2::Result<()> {
        let mut stacks = STACKS.lock().unwrap();
        let index = usize::try_from(stack).unwrap().wrapping_sub(1);
        let item = stacks
            .get_mut(index)
            .and_then(Option::as_mut)
            .ok_or_else(|| Error::not_found("no stack"))?;
        f(item);
        Ok(())
    }

    /// A compound inside `c`, created when missing.
    fn child<'a>(c: &'a mut Compound, key: &str) -> &'a mut Compound {
        if !matches!(c.get(key), Some(Tag::Compound(_))) {
            c.insert(key.to_owned(), Tag::Compound(Compound::new()));
        }
        match c.get_mut(key) {
            Some(Tag::Compound(c)) => c,
            _ => unreachable!(),
        }
    }

    /// The persistent data of an item, as the server keeps it.
    fn values_of(item: &mut Compound) -> &mut Compound {
        child(
            child(child(item, "components"), "minecraft:custom_data"),
            "PublicBukkitValues",
        )
    }

    impl v2::ItemsGlobal for FakeServer {
        fn from_snbt(&self, _: &v2::Caller<'_>, text: &str) -> v2::Result<ItemStack> {
            let item = snbt::parse_compound(text).map_err(|_| Error::invalid("SNBT"))?;
            let mut stacks = STACKS.lock().unwrap();
            stacks.push(Some(item));
            Ok(u64::try_from(stacks.len()).unwrap())
        }

        fn to_snbt(&self, _: &v2::Caller<'_>, stack: ItemStack) -> v2::Result<String> {
            Ok(snbt::to_string(&Tag::Compound(stack_of(stack)?)))
        }

        fn release(&self, _: &v2::Caller<'_>, stack: ItemStack) -> v2::Result<()> {
            edit(stack, |_| ())?;
            let index = usize::try_from(stack).unwrap() - 1;
            STACKS.lock().unwrap()[index] = None;
            Ok(())
        }

        fn set_count(&self, _: &v2::Caller<'_>, stack: ItemStack, count: u32) -> v2::Result<()> {
            edit(stack, |item| {
                item.insert("count".to_owned(), Tag::Int(i32::try_from(count).unwrap()));
            })
        }

        fn set_component(
            &self,
            _: &v2::Caller<'_>,
            stack: ItemStack,
            name: &str,
            value: &str,
        ) -> v2::Result<()> {
            let value = (!value.is_empty())
                .then(|| snbt::parse(value).map_err(|_| Error::invalid("SNBT")))
                .transpose()?;
            edit(stack, |item| {
                let components = child(item, "components");
                match value {
                    Some(v) => {
                        components.insert(name.to_owned(), v);
                    }
                    None => {
                        components.remove(name);
                    }
                }
            })
        }

        fn data(
            &self,
            caller: &v2::Caller<'_>,
            stack: ItemStack,
            key: &str,
            out: &mut dyn FnMut(&DataValue),
        ) -> v2::Result<()> {
            let key =
                persistent::qualified_key(caller.id(), key).ok_or_else(|| Error::invalid("key"))?;
            let mut item = stack_of(stack)?;
            let tag = values_of(&mut item)
                .get(&key)
                .cloned()
                .ok_or_else(|| Error::not_found("no data"))?;
            let (kind, bytes) = persistent::bytes_of(&tag);
            out(&DataValue {
                kind,
                bytes: soulshale_abi::v2::Bytes {
                    ptr: bytes.as_ptr(),
                    len: bytes.len(),
                },
            });
            Ok(())
        }

        fn set_data(
            &self,
            caller: &v2::Caller<'_>,
            stack: ItemStack,
            key: &str,
            value: &DataValue,
        ) -> v2::Result<()> {
            let key =
                persistent::qualified_key(caller.id(), key).ok_or_else(|| Error::invalid("key"))?;
            // SAFETY: the plugin's bytes are valid for the call.
            let bytes = unsafe { v2::generate::bytes_arg(value.bytes) };
            let tag = persistent::tag(value.kind, bytes).ok_or_else(|| Error::invalid("value"))?;
            edit(stack, |item| {
                values_of(item).insert(key, tag);
            })
        }

        fn create(
            &self,
            _: &soulshale_plugin_host::v2::Caller<'_>,
            _: u32,
            _: u32,
        ) -> soulshale_plugin_host::v2::Result<u64> {
            Err(soulshale_plugin_host::v2::Error::unsupported())
        }
        fn from_nbt(
            &self,
            _: &soulshale_plugin_host::v2::Caller<'_>,
            _: &[u8],
        ) -> soulshale_plugin_host::v2::Result<u64> {
            Err(soulshale_plugin_host::v2::Error::unsupported())
        }
        fn to_nbt(
            &self,
            _: &soulshale_plugin_host::v2::Caller<'_>,
            _: u64,
        ) -> soulshale_plugin_host::v2::Result<Vec<u8>> {
            Err(soulshale_plugin_host::v2::Error::unsupported())
        }
        fn copy(
            &self,
            _: &soulshale_plugin_host::v2::Caller<'_>,
            _: u64,
        ) -> soulshale_plugin_host::v2::Result<u64> {
            Err(soulshale_plugin_host::v2::Error::unsupported())
        }
        fn kind(
            &self,
            _: &soulshale_plugin_host::v2::Caller<'_>,
            _: u64,
        ) -> soulshale_plugin_host::v2::Result<u32> {
            Err(soulshale_plugin_host::v2::Error::unsupported())
        }
        fn count(
            &self,
            _: &soulshale_plugin_host::v2::Caller<'_>,
            _: u64,
        ) -> soulshale_plugin_host::v2::Result<u32> {
            Err(soulshale_plugin_host::v2::Error::unsupported())
        }
        fn same(
            &self,
            _: &soulshale_plugin_host::v2::Caller<'_>,
            _: u64,
            _: u64,
        ) -> soulshale_plugin_host::v2::Result<bool> {
            Err(soulshale_plugin_host::v2::Error::unsupported())
        }
        fn component(
            &self,
            _: &soulshale_plugin_host::v2::Caller<'_>,
            _: u64,
            _: &str,
        ) -> soulshale_plugin_host::v2::Result<std::string::String> {
            Err(soulshale_plugin_host::v2::Error::unsupported())
        }
        fn remove_data(
            &self,
            _: &soulshale_plugin_host::v2::Caller<'_>,
            _: u64,
            _: &str,
        ) -> soulshale_plugin_host::v2::Result<()> {
            Err(soulshale_plugin_host::v2::Error::unsupported())
        }
        fn data_keys(
            &self,
            _: &soulshale_plugin_host::v2::Caller<'_>,
            _: u64,
            _: &mut dyn for<'a> FnMut(&'a soulshale_abi::Str),
        ) -> soulshale_plugin_host::v2::Result<()> {
            Err(soulshale_plugin_host::v2::Error::unsupported())
        }

        fn enchant_with_levels(
            &self,
            _: &soulshale_plugin_host::v2::Caller<'_>,
            _: soulshale_abi::v2::ItemStack,
            _: i32,
            _: bool,
            _: i64,
        ) -> soulshale_plugin_host::v2::Result<soulshale_abi::v2::ItemStack> {
            Err(soulshale_plugin_host::v2::Error::unsupported())
        }
        fn damage_item(
            &self,
            _: &soulshale_plugin_host::v2::Caller<'_>,
            _: soulshale_abi::v2::ItemStack,
            _: i32,
            _: bool,
        ) -> soulshale_plugin_host::v2::Result<soulshale_abi::v2::ItemStack> {
            Err(soulshale_plugin_host::v2::Error::unsupported())
        }
        fn fuel_ticks(
            &self,
            _: &soulshale_plugin_host::v2::Caller<'_>,
            _: soulshale_abi::v2::ItemStack,
        ) -> soulshale_plugin_host::v2::Result<i32> {
            Err(soulshale_plugin_host::v2::Error::unsupported())
        }
    }

    soulshale_plugin_host::unsupported!(
        soulshale_abi::soulshale_bedrock,
        soulshale_abi::v2::bedrock,
        global,
        v2::BedrockGlobal,
        FakeServer
    );
    impl v2::WorldHandles for FakeServer {
        fn current_handle(&self, index: u32) -> Option<soulshale_abi::v2::WorldHandle> {
            Some(soulshale_abi::v2::WorldHandle {
                index,
                generation: 0,
            })
        }
    }
    impl v2::BossBarsGlobal for FakeServer {
        fn create(&self, _: &v2::Caller<'_>, key: &str, name: Text<'_>) -> v2::Result<()> {
            self.record(format!("bossbar Create {{ key: {key:?}, name: {name:?} }}"));
            Ok(())
        }
        fn get(&self, _: &v2::Caller<'_>, _: &str) -> v2::Result<BossBarState> {
            Ok(BossBarState {
                size: soulshale_abi::size_of::<BossBarState>(),
                value: 0,
                max: 100,
                color: 0,
                style: 0,
                visible: 1,
            })
        }
        fn set(&self, _: &v2::Caller<'_>, key: &str, state: &BossBarState) -> v2::Result<()> {
            self.record(format!(
                "bossbar Set {{ key: {key:?}, color: {} }}",
                state.color
            ));
            Ok(())
        }
        fn show(&self, _: &v2::Caller<'_>, key: &str, player: Uuid, shown: bool) -> v2::Result<()> {
            self.record(format!(
                "bossbar Player {{ key: {key:?}, player: {}, show: {shown} }}",
                player.to_u128()
            ));
            Ok(())
        }

        fn remove(
            &self,
            _: &soulshale_plugin_host::v2::Caller<'_>,
            _: &str,
        ) -> soulshale_plugin_host::v2::Result<()> {
            Err(soulshale_plugin_host::v2::Error::unsupported())
        }
        fn set_name(
            &self,
            _: &soulshale_plugin_host::v2::Caller<'_>,
            _: &str,
            _: soulshale_plugin_host::Text<'_>,
        ) -> soulshale_plugin_host::v2::Result<()> {
            Err(soulshale_plugin_host::v2::Error::unsupported())
        }
        fn list(
            &self,
            _: &soulshale_plugin_host::v2::Caller<'_>,
            _: &mut dyn for<'a> FnMut(&'a soulshale_abi::Str),
        ) -> soulshale_plugin_host::v2::Result<()> {
            Err(soulshale_plugin_host::v2::Error::unsupported())
        }
        fn info(
            &self,
            _: &soulshale_plugin_host::v2::Caller<'_>,
            _: &str,
            _: &mut dyn for<'a> FnMut(&'a soulshale_abi::v2::bossbars::BossBarInfo),
        ) -> soulshale_plugin_host::v2::Result<()> {
            Err(soulshale_plugin_host::v2::Error::unsupported())
        }
    }
    soulshale_plugin_host::unsupported!(
        soulshale_abi::soulshale_chunks,
        soulshale_abi::v2::chunks,
        global,
        v2::ChunksGlobal,
        FakeServer
    );
    soulshale_plugin_host::unsupported!(
        soulshale_abi::soulshale_commands,
        soulshale_abi::v2::commands,
        global,
        v2::CommandsGlobal,
        FakeServer
    );
    soulshale_plugin_host::unsupported!(
        soulshale_abi::soulshale_data,
        soulshale_abi::v2::data,
        global,
        v2::DataGlobal,
        FakeServer
    );
    soulshale_plugin_host::unsupported!(
        soulshale_abi::soulshale_hosting,
        soulshale_abi::v2::hosting,
        global,
        v2::HostingGlobal,
        FakeServer
    );
    soulshale_plugin_host::unsupported!(
        soulshale_abi::soulshale_maps,
        soulshale_abi::v2::maps,
        global,
        v2::MapsGlobal,
        FakeServer
    );
    impl v2::PlayersGlobal for FakeServer {
        fn online(&self, _: &v2::Caller<'_>, out: &mut dyn FnMut(&Uuid)) -> v2::Result<()> {
            self.online_calls.fetch_add(1, Ordering::Relaxed);
            out(&Uuid::from_u128(super::super::PLAYER));
            Ok(())
        }
        fn name(&self, _: &v2::Caller<'_>, player: Uuid) -> v2::Result<String> {
            (player.to_u128() == super::super::PLAYER)
                .then(|| "Alex".to_owned())
                .ok_or_else(|| v2::Error::not_found("offline"))
        }
        fn info(&self, _: &v2::Caller<'_>, player: Uuid) -> v2::Result<PlayerInfo> {
            if player.to_u128() != super::super::PLAYER {
                return Err(v2::Error::not_found("offline"));
            }
            Ok(PlayerInfo {
                size: soulshale_abi::size_of::<PlayerInfo>(),
                world: WorldHandle {
                    index: 0,
                    generation: 0,
                },
                game_mode: 0,
                op_level: 0,
                ping: 0,
            })
        }
        fn send_message(&self, _: &v2::Caller<'_>, player: Uuid, text: Text<'_>) -> v2::Result<()> {
            let (Text::Plain(s) | Text::Json(s)) = text;
            self.messages
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner)
                .push((player.to_u128(), s.to_owned()));
            Ok(())
        }
        fn send_action_bar(&self, _: &v2::Caller<'_>, _: Uuid, text: Text<'_>) -> v2::Result<()> {
            let (Text::Plain(s) | Text::Json(s)) = text;
            self.action_bars
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner)
                .push(s.to_owned());
            Ok(())
        }
        fn kick(&self, _: &v2::Caller<'_>, _: Uuid, _: Text<'_>) -> v2::Result<()> {
            Ok(())
        }
        fn set_tab_list(
            &self,
            _: &v2::Caller<'_>,
            _: Uuid,
            _: Text<'_>,
            _: Text<'_>,
        ) -> v2::Result<()> {
            Ok(())
        }
        fn play_sound(&self, _: &v2::Caller<'_>, _: Uuid, sound: &SoundSpec) -> v2::Result<()> {
            // SAFETY: the plugin's record is valid for the call.
            let name = unsafe { v2::record_str(sound.sound) }?;
            self.record(format!("sound {name}"));
            Ok(())
        }
        fn spawn_particle(
            &self,
            _: &v2::Caller<'_>,
            _: Uuid,
            particles: &ParticleSpec,
        ) -> v2::Result<()> {
            // SAFETY: the plugin's record is valid for the call.
            let text = unsafe { v2::record_str(particles.particle) }?;
            let name = text.split('{').next().unwrap_or_default().trim();
            self.record(format!("particle {name} {}", particles.count));
            Ok(())
        }

        fn find(
            &self,
            _: &soulshale_plugin_host::v2::Caller<'_>,
            _: &str,
        ) -> soulshale_plugin_host::v2::Result<soulshale_abi::Uuid> {
            Err(soulshale_plugin_host::v2::Error::unsupported())
        }
        fn client(
            &self,
            _: &soulshale_plugin_host::v2::Caller<'_>,
            _: soulshale_abi::Uuid,
            _: &mut dyn for<'a> FnMut(&'a soulshale_abi::v2::players::ClientInfo),
        ) -> soulshale_plugin_host::v2::Result<()> {
            Err(soulshale_plugin_host::v2::Error::unsupported())
        }
        fn send_title(
            &self,
            _: &soulshale_plugin_host::v2::Caller<'_>,
            _: soulshale_abi::Uuid,
            _: &soulshale_abi::v2::players::TitleSpec,
        ) -> soulshale_plugin_host::v2::Result<()> {
            Err(soulshale_plugin_host::v2::Error::unsupported())
        }
        fn stop_sound(
            &self,
            _: &soulshale_plugin_host::v2::Caller<'_>,
            _: soulshale_abi::Uuid,
            _: &str,
            _: u32,
        ) -> soulshale_plugin_host::v2::Result<()> {
            Err(soulshale_plugin_host::v2::Error::unsupported())
        }
        fn transfer(
            &self,
            _: &soulshale_plugin_host::v2::Caller<'_>,
            _: soulshale_abi::Uuid,
            _: &str,
            _: u32,
        ) -> soulshale_plugin_host::v2::Result<()> {
            Err(soulshale_plugin_host::v2::Error::unsupported())
        }
        fn move_to(
            &self,
            _: &soulshale_plugin_host::v2::Caller<'_>,
            _: soulshale_abi::Uuid,
            _: &soulshale_abi::v2::Location,
        ) -> soulshale_plugin_host::v2::Result<()> {
            Err(soulshale_plugin_host::v2::Error::unsupported())
        }
        fn saved_data(
            &self,
            _: &soulshale_plugin_host::v2::Caller<'_>,
            _: soulshale_abi::Uuid,
        ) -> soulshale_plugin_host::v2::Result<Vec<u8>> {
            Err(soulshale_plugin_host::v2::Error::unsupported())
        }
        fn save_data(
            &self,
            _: &soulshale_plugin_host::v2::Caller<'_>,
            _: soulshale_abi::Uuid,
            _: &[u8],
        ) -> soulshale_plugin_host::v2::Result<()> {
            Err(soulshale_plugin_host::v2::Error::unsupported())
        }
        fn send_block_changes(
            &self,
            _: &soulshale_plugin_host::v2::Caller<'_>,
            _: soulshale_abi::Uuid,
            _: &[soulshale_abi::v2::players::BlockChange],
        ) -> soulshale_plugin_host::v2::Result<()> {
            Err(soulshale_plugin_host::v2::Error::unsupported())
        }
        fn send_sign(
            &self,
            _: &soulshale_plugin_host::v2::Caller<'_>,
            _: soulshale_abi::Uuid,
            _: soulshale_abi::v2::BlockPos,
            _: &soulshale_abi::v2::players::SignSpec,
        ) -> soulshale_plugin_host::v2::Result<()> {
            Err(soulshale_plugin_host::v2::Error::unsupported())
        }
        fn send_equipment(
            &self,
            _: &soulshale_plugin_host::v2::Caller<'_>,
            _: soulshale_abi::Uuid,
            _: i32,
            _: &[soulshale_abi::v2::players::EquipmentItem],
        ) -> soulshale_plugin_host::v2::Result<()> {
            Err(soulshale_plugin_host::v2::Error::unsupported())
        }
        fn push_resource_pack(
            &self,
            _: &soulshale_plugin_host::v2::Caller<'_>,
            _: soulshale_abi::Uuid,
            _: &soulshale_abi::v2::players::ResourcePackSpec,
        ) -> soulshale_plugin_host::v2::Result<()> {
            Err(soulshale_plugin_host::v2::Error::unsupported())
        }
        fn pop_resource_pack(
            &self,
            _: &soulshale_plugin_host::v2::Caller<'_>,
            _: soulshale_abi::Uuid,
            _: soulshale_abi::Uuid,
            _: bool,
        ) -> soulshale_plugin_host::v2::Result<()> {
            Err(soulshale_plugin_host::v2::Error::unsupported())
        }
        fn set_list_name(
            &self,
            _: &soulshale_plugin_host::v2::Caller<'_>,
            _: soulshale_abi::Uuid,
            _: soulshale_plugin_host::Text<'_>,
        ) -> soulshale_plugin_host::v2::Result<()> {
            Err(soulshale_plugin_host::v2::Error::unsupported())
        }
        fn set_list_order(
            &self,
            _: &soulshale_plugin_host::v2::Caller<'_>,
            _: soulshale_abi::Uuid,
            _: i32,
        ) -> soulshale_plugin_host::v2::Result<()> {
            Err(soulshale_plugin_host::v2::Error::unsupported())
        }
        fn play_times(
            &self,
            _: &soulshale_plugin_host::v2::Caller<'_>,
            _: soulshale_abi::Uuid,
        ) -> soulshale_plugin_host::v2::Result<soulshale_abi::v2::players::PlayTimes> {
            Err(soulshale_plugin_host::v2::Error::unsupported())
        }
        fn position(
            &self,
            _: &soulshale_plugin_host::v2::Caller<'_>,
            _: soulshale_abi::Uuid,
        ) -> soulshale_plugin_host::v2::Result<soulshale_abi::v2::players::PlayerPosition> {
            Err(soulshale_plugin_host::v2::Error::unsupported())
        }
        fn positions(
            &self,
            _: &soulshale_plugin_host::v2::Caller<'_>,
            _: &mut dyn FnMut(&soulshale_abi::v2::players::PlayerPosition),
        ) -> soulshale_plugin_host::v2::Result<()> {
            Err(soulshale_plugin_host::v2::Error::unsupported())
        }
    }
    impl v2::NetworkGlobal for FakeServer {
        fn reconfigure(&self, _: &v2::Caller<'_>, _: soulshale_abi::Uuid) -> v2::Result<()> {
            Err(v2::Error::unsupported())
        }
        fn send_connection(&self, _: &v2::Caller<'_>, _: u64, _: &[u8], _: u32) -> v2::Result<()> {
            Err(v2::Error::unsupported())
        }
        fn receive_connection(
            &self,
            _: &v2::Caller<'_>,
            _: u64,
            _: &[u8],
            _: u32,
        ) -> v2::Result<()> {
            Err(v2::Error::unsupported())
        }
        fn hold_configuration(&self, _: &v2::Caller<'_>, _: u64) -> v2::Result<()> {
            Err(v2::Error::unsupported())
        }
        fn set_login_profile(
            &self,
            _: &v2::Caller<'_>,
            _: u64,
            _: soulshale_abi::Uuid,
            _: &str,
            _: &str,
        ) -> v2::Result<()> {
            Err(v2::Error::unsupported())
        }
        fn release_configuration(&self, _: &v2::Caller<'_>, _: u64) -> v2::Result<()> {
            Err(v2::Error::unsupported())
        }
        fn send_plugin_message(
            &self,
            _: &v2::Caller<'_>,
            _: Uuid,
            channel: &str,
            data: &[u8],
        ) -> v2::Result<()> {
            self.record(format!(
                "message {channel} {}",
                String::from_utf8_lossy(data)
            ));
            Ok(())
        }

        fn send(
            &self,
            _: &soulshale_plugin_host::v2::Caller<'_>,
            _: soulshale_abi::Uuid,
            _: &[u8],
            _: u32,
        ) -> soulshale_plugin_host::v2::Result<()> {
            Err(soulshale_plugin_host::v2::Error::unsupported())
        }
        fn receive(
            &self,
            _: &soulshale_plugin_host::v2::Caller<'_>,
            _: soulshale_abi::Uuid,
            _: &[u8],
            _: u32,
        ) -> soulshale_plugin_host::v2::Result<()> {
            Err(soulshale_plugin_host::v2::Error::unsupported())
        }
    }
    soulshale_plugin_host::unsupported!(
        soulshale_abi::soulshale_scheduler,
        soulshale_abi::v2::scheduler,
        global,
        v2::SchedulerGlobal,
        FakeServer
    );
    impl v2::ScoreboardGlobal for FakeServer {
        fn objective_add(
            &self,
            _: &v2::Caller<'_>,
            name: &str,
            criteria: &str,
            display: Text<'_>,
        ) -> v2::Result<()> {
            self.record(format!(
                "scoreboard AddObjective {{ name: {name:?}, criteria: {criteria:?}, display: {display:?} }}"
            ));
            Ok(())
        }
        fn objective_display(&self, _: &v2::Caller<'_>, slot: u32, name: &str) -> v2::Result<()> {
            let objective = (!name.is_empty()).then_some(name);
            self.record(format!(
                "scoreboard Display {{ slot: {slot}, objective: {objective:?} }}"
            ));
            Ok(())
        }
        fn score(&self, _: &v2::Caller<'_>, objective: &str, holder: &str) -> v2::Result<i32> {
            self.record(format!(
                "scoreboard GetScore {{ objective: {objective:?}, holder: {holder:?} }}"
            ));
            Err(v2::Error::not_found("no score"))
        }
        fn score_set(
            &self,
            _: &v2::Caller<'_>,
            objective: &str,
            holder: &str,
            value: i32,
        ) -> v2::Result<()> {
            self.record(format!(
                "scoreboard SetScore {{ objective: {objective:?}, holder: {holder:?}, value: {value} }}"
            ));
            Ok(())
        }

        fn objective_remove(
            &self,
            _: &soulshale_plugin_host::v2::Caller<'_>,
            _: &str,
        ) -> soulshale_plugin_host::v2::Result<()> {
            Err(soulshale_plugin_host::v2::Error::unsupported())
        }
        fn score_reset(
            &self,
            _: &soulshale_plugin_host::v2::Caller<'_>,
            _: &str,
            _: &str,
        ) -> soulshale_plugin_host::v2::Result<()> {
            Err(soulshale_plugin_host::v2::Error::unsupported())
        }
        fn team_add(
            &self,
            _: &soulshale_plugin_host::v2::Caller<'_>,
            _: &str,
        ) -> soulshale_plugin_host::v2::Result<()> {
            Err(soulshale_plugin_host::v2::Error::unsupported())
        }
        fn team_remove(
            &self,
            _: &soulshale_plugin_host::v2::Caller<'_>,
            _: &str,
        ) -> soulshale_plugin_host::v2::Result<()> {
            Err(soulshale_plugin_host::v2::Error::unsupported())
        }
        fn team_join(
            &self,
            _: &soulshale_plugin_host::v2::Caller<'_>,
            _: &str,
            _: &str,
        ) -> soulshale_plugin_host::v2::Result<()> {
            Err(soulshale_plugin_host::v2::Error::unsupported())
        }
        fn team_leave(
            &self,
            _: &soulshale_plugin_host::v2::Caller<'_>,
            _: &str,
        ) -> soulshale_plugin_host::v2::Result<()> {
            Err(soulshale_plugin_host::v2::Error::unsupported())
        }
        fn team_set(
            &self,
            _: &soulshale_plugin_host::v2::Caller<'_>,
            _: &str,
            _: u32,
            _: &str,
        ) -> soulshale_plugin_host::v2::Result<()> {
            Err(soulshale_plugin_host::v2::Error::unsupported())
        }
        fn team_of(
            &self,
            _: &soulshale_plugin_host::v2::Caller<'_>,
            _: &str,
        ) -> soulshale_plugin_host::v2::Result<std::string::String> {
            Err(soulshale_plugin_host::v2::Error::unsupported())
        }
        fn teams(
            &self,
            _: &soulshale_plugin_host::v2::Caller<'_>,
            _: &mut dyn for<'a> FnMut(&'a soulshale_abi::Str),
        ) -> soulshale_plugin_host::v2::Result<()> {
            Err(soulshale_plugin_host::v2::Error::unsupported())
        }
        fn team(
            &self,
            _: &soulshale_plugin_host::v2::Caller<'_>,
            _: &str,
            _: &mut dyn for<'a> FnMut(&'a soulshale_abi::v2::scoreboard::TeamInfo),
        ) -> soulshale_plugin_host::v2::Result<()> {
            Err(soulshale_plugin_host::v2::Error::unsupported())
        }
        fn objectives(
            &self,
            _: &v2::Caller<'_>,
            _: &mut dyn FnMut(&soulshale_abi::v2::scoreboard::ObjectiveInfo),
        ) -> v2::Result<()> {
            Err(v2::Error::unsupported())
        }
        fn objective_set(
            &self,
            _: &v2::Caller<'_>,
            _: &str,
            _: Text<'_>,
            _: u32,
        ) -> v2::Result<()> {
            Err(v2::Error::unsupported())
        }
        fn objective_set_format(
            &self,
            _: &v2::Caller<'_>,
            _: &str,
            _: u32,
            _: Text<'_>,
        ) -> v2::Result<()> {
            Err(v2::Error::unsupported())
        }
        fn scores(
            &self,
            _: &v2::Caller<'_>,
            _: &str,
            _: &mut dyn FnMut(&soulshale_abi::v2::scoreboard::ScoreInfo),
        ) -> v2::Result<()> {
            Err(v2::Error::unsupported())
        }
        fn holders(
            &self,
            _: &v2::Caller<'_>,
            _: &mut dyn FnMut(&soulshale_abi::v2::Str),
        ) -> v2::Result<()> {
            Err(v2::Error::unsupported())
        }
        fn score_set_locked(
            &self,
            _: &v2::Caller<'_>,
            _: &str,
            _: &str,
            _: bool,
        ) -> v2::Result<()> {
            Err(v2::Error::unsupported())
        }
        fn score_set_display(
            &self,
            _: &v2::Caller<'_>,
            _: &str,
            _: &str,
            _: Text<'_>,
        ) -> v2::Result<()> {
            Err(v2::Error::unsupported())
        }
        fn score_set_format(
            &self,
            _: &v2::Caller<'_>,
            _: &str,
            _: &str,
            _: u32,
            _: Text<'_>,
        ) -> v2::Result<()> {
            Err(v2::Error::unsupported())
        }
    }
    impl v2::ServerGlobal for FakeServer {
        fn next_entity_id(&self, _: &v2::Caller<'_>) -> v2::Result<i32> {
            Err(v2::Error::unsupported())
        }
        fn frozen_ticks_to_run(&self, _: &v2::Caller<'_>) -> v2::Result<i32> {
            Err(v2::Error::unsupported())
        }
        fn set_max_players(&self, _: &v2::Caller<'_>, _: i32) -> v2::Result<()> {
            Err(v2::Error::unsupported())
        }
        fn set_pause_when_empty(&self, _: &v2::Caller<'_>, _: i32) -> v2::Result<()> {
            Err(v2::Error::unsupported())
        }
        fn set_respawn_world(
            &self,
            _: &v2::Caller<'_>,
            _: soulshale_abi::v2::WorldHandle,
        ) -> v2::Result<()> {
            Err(v2::Error::unsupported())
        }
        fn update_resources(&self, _: &v2::Caller<'_>) -> v2::Result<()> {
            Err(v2::Error::unsupported())
        }

        fn broadcast(&self, _: &v2::Caller<'_>, _: Text<'_>) -> v2::Result<()> {
            Ok(())
        }
        fn set_motd(&self, _: &v2::Caller<'_>, motd: Text<'_>) -> v2::Result<()> {
            self.record(format!("motd {motd:?}"));
            Ok(())
        }

        fn stats(
            &self,
            _: &soulshale_plugin_host::v2::Caller<'_>,
        ) -> soulshale_plugin_host::v2::Result<soulshale_abi::v2::server::ServerStats> {
            Err(soulshale_plugin_host::v2::Error::unsupported())
        }
        fn access_set(
            &self,
            _: &soulshale_plugin_host::v2::Caller<'_>,
            _: &soulshale_abi::v2::server::AccessEntry,
            _: bool,
        ) -> soulshale_plugin_host::v2::Result<()> {
            Err(soulshale_plugin_host::v2::Error::unsupported())
        }
        fn access_get(
            &self,
            _: &soulshale_plugin_host::v2::Caller<'_>,
            _: u32,
            _: soulshale_abi::Uuid,
            _: &str,
        ) -> soulshale_plugin_host::v2::Result<bool> {
            Err(soulshale_plugin_host::v2::Error::unsupported())
        }
        fn access_list(
            &self,
            _: &soulshale_plugin_host::v2::Caller<'_>,
            _: u32,
            _: &mut dyn for<'a> FnMut(&'a soulshale_abi::Uuid),
        ) -> soulshale_plugin_host::v2::Result<()> {
            Err(soulshale_plugin_host::v2::Error::unsupported())
        }

        fn tick_state(
            &self,
            _: &soulshale_plugin_host::v2::Caller<'_>,
        ) -> soulshale_plugin_host::v2::Result<u32> {
            Err(soulshale_plugin_host::v2::Error::unsupported())
        }
        fn set_pause_allowed(
            &self,
            _: &soulshale_plugin_host::v2::Caller<'_>,
            _: bool,
        ) -> soulshale_plugin_host::v2::Result<()> {
            Err(soulshale_plugin_host::v2::Error::unsupported())
        }
        fn save_players(
            &self,
            _: &soulshale_plugin_host::v2::Caller<'_>,
        ) -> soulshale_plugin_host::v2::Result<()> {
            Err(soulshale_plugin_host::v2::Error::unsupported())
        }
        fn whitelist_enforced(
            &self,
            _: &soulshale_plugin_host::v2::Caller<'_>,
        ) -> soulshale_plugin_host::v2::Result<bool> {
            Err(soulshale_plugin_host::v2::Error::unsupported())
        }
        fn set_whitelist_enforced(
            &self,
            _: &soulshale_plugin_host::v2::Caller<'_>,
            _: bool,
        ) -> soulshale_plugin_host::v2::Result<()> {
            Err(soulshale_plugin_host::v2::Error::unsupported())
        }
        fn spawn_protection(
            &self,
            _: &soulshale_plugin_host::v2::Caller<'_>,
        ) -> soulshale_plugin_host::v2::Result<i32> {
            Err(soulshale_plugin_host::v2::Error::unsupported())
        }
        fn set_spawn_protection(
            &self,
            _: &soulshale_plugin_host::v2::Caller<'_>,
            _: i32,
        ) -> soulshale_plugin_host::v2::Result<()> {
            Err(soulshale_plugin_host::v2::Error::unsupported())
        }
        fn respawn_world(
            &self,
            _: &soulshale_plugin_host::v2::Caller<'_>,
        ) -> soulshale_plugin_host::v2::Result<soulshale_abi::v2::WorldHandle> {
            Err(soulshale_plugin_host::v2::Error::unsupported())
        }
        fn maintenance(
            &self,
            _: &soulshale_plugin_host::v2::Caller<'_>,
        ) -> soulshale_plugin_host::v2::Result<bool> {
            Err(soulshale_plugin_host::v2::Error::unsupported())
        }
        fn set_maintenance(
            &self,
            _: &soulshale_plugin_host::v2::Caller<'_>,
            _: bool,
            _: &str,
        ) -> soulshale_plugin_host::v2::Result<()> {
            Err(soulshale_plugin_host::v2::Error::unsupported())
        }
        fn schedule_restart(
            &self,
            _: &soulshale_plugin_host::v2::Caller<'_>,
            _: u32,
            _: &str,
        ) -> soulshale_plugin_host::v2::Result<()> {
            Err(soulshale_plugin_host::v2::Error::unsupported())
        }
        fn cancel_restart(
            &self,
            _: &soulshale_plugin_host::v2::Caller<'_>,
        ) -> soulshale_plugin_host::v2::Result<bool> {
            Err(soulshale_plugin_host::v2::Error::unsupported())
        }
        fn start_backup(
            &self,
            _: &soulshale_plugin_host::v2::Caller<'_>,
        ) -> soulshale_plugin_host::v2::Result<()> {
            Err(soulshale_plugin_host::v2::Error::unsupported())
        }
        fn start_pregen(
            &self,
            _: &soulshale_plugin_host::v2::Caller<'_>,
            _: soulshale_abi::v2::WorldHandle,
            _: i32,
            _: i32,
            _: i32,
        ) -> soulshale_plugin_host::v2::Result<()> {
            Err(soulshale_plugin_host::v2::Error::unsupported())
        }
        fn cancel_pregen(
            &self,
            _: &soulshale_plugin_host::v2::Caller<'_>,
            _: soulshale_abi::v2::WorldHandle,
        ) -> soulshale_plugin_host::v2::Result<bool> {
            Err(soulshale_plugin_host::v2::Error::unsupported())
        }
        fn vanished(
            &self,
            _: &soulshale_plugin_host::v2::Caller<'_>,
            _: soulshale_abi::v2::Uuid,
        ) -> soulshale_plugin_host::v2::Result<bool> {
            Err(soulshale_plugin_host::v2::Error::unsupported())
        }
        fn set_vanished(
            &self,
            _: &soulshale_plugin_host::v2::Caller<'_>,
            _: soulshale_abi::v2::Uuid,
            _: bool,
        ) -> soulshale_plugin_host::v2::Result<()> {
            Err(soulshale_plugin_host::v2::Error::unsupported())
        }
        fn tick_times(
            &self,
            _: &soulshale_plugin_host::v2::Caller<'_>,
            _: &mut dyn for<'a> FnMut(&'a i64),
        ) -> soulshale_plugin_host::v2::Result<()> {
            Err(soulshale_plugin_host::v2::Error::unsupported())
        }
    }
    soulshale_plugin_host::unsupported!(
        soulshale_abi::soulshale_ai,
        soulshale_abi::v2::ai,
        read,
        v2::AiRead,
        FakeWorld
    );
    soulshale_plugin_host::unsupported!(
        soulshale_abi::soulshale_loot,
        soulshale_abi::v2::loot,
        read,
        v2::LootRead,
        FakeWorld
    );
    soulshale_plugin_host::unsupported!(
        soulshale_abi::soulshale_raids,
        soulshale_abi::v2::raids,
        read,
        v2::RaidsRead,
        FakeWorld
    );
    impl v2::RaidsWrite for FakeWorld {}
    impl v2::CommandsWrite for FakeWorld {}
    soulshale_plugin_host::unsupported!(
        soulshale_abi::soulshale_bossbars,
        soulshale_abi::v2::bossbars,
        read,
        v2::BossBarsRead,
        FakeWorld
    );
    impl v2::BossBarsWrite for FakeWorld {}
    impl v2::AiWrite for FakeWorld {
        fn add_goal(&mut self, mob: Uuid, goal: &GoalSpec) -> v2::Result<u64> {
            let goal = PluginGoal::of_caller(goal)?;
            self.changes.push(format!(
                "goal {} priority={} flags={}",
                mob.to_u128(),
                goal.priority(),
                goal.flags()
            ));
            self.goals.push(goal);
            Ok(self.goals.len() as u64)
        }
    }
    soulshale_plugin_host::unsupported!(
        soulshale_abi::soulshale_chunks,
        soulshale_abi::v2::chunks,
        read,
        v2::ChunksRead,
        FakeWorld
    );
    impl v2::ChunksWrite for FakeWorld {}
    impl v2::EntitiesRead for FakeWorld {
        fn location(&self, entity: Uuid) -> v2::Result<Location> {
            if entity.to_u128() != PLAYER {
                return Err(v2::Error::not_found("no such entity"));
            }
            Ok(Location {
                world: self.handle(),
                pos: Vec3 {
                    x: 1.0,
                    y: 64.0,
                    z: 2.0,
                },
                yaw: 0.0,
                pitch: 0.0,
            })
        }

        fn data(&self, entity: Uuid, key: &str, out: &mut dyn FnMut(&DataValue)) -> v2::Result<()> {
            if entity.to_u128() != PLAYER {
                return Err(v2::Error::not_found("no such entity"));
            }
            let key = persistent::key(key)?;
            let tag = self
                .data
                .get(&key)
                .ok_or_else(|| v2::Error::not_found("no value"))?;
            persistent::deliver(tag, out);
            Ok(())
        }

        fn data_keys(&self, entity: Uuid, out: &mut dyn FnMut(&Str)) -> v2::Result<()> {
            if entity.to_u128() != PLAYER {
                return Err(v2::Error::not_found("no such entity"));
            }
            for (k, _) in self.data.iter() {
                out(&Str::new(k));
            }
            Ok(())
        }

        fn kind(&self, _: soulshale_abi::Uuid) -> soulshale_plugin_host::v2::Result<u32> {
            Err(soulshale_plugin_host::v2::Error::unsupported())
        }
        fn near(
            &self,
            _: soulshale_abi::v2::WorldHandle,
            _: soulshale_abi::Vec3,
            _: f64,
            _: u32,
            _: &mut dyn for<'a> FnMut(&'a soulshale_abi::Uuid),
        ) -> soulshale_plugin_host::v2::Result<()> {
            Err(soulshale_plugin_host::v2::Error::unsupported())
        }
        fn in_box(
            &self,
            _: soulshale_abi::v2::WorldHandle,
            _: soulshale_abi::Aabb,
            _: u32,
            _: &mut dyn for<'a> FnMut(&'a soulshale_abi::v2::entities::EntityInfo),
        ) -> soulshale_plugin_host::v2::Result<()> {
            Err(soulshale_plugin_host::v2::Error::unsupported())
        }
        fn get(
            &self,
            _: soulshale_abi::Uuid,
            _: u32,
        ) -> soulshale_plugin_host::v2::Result<soulshale_abi::v2::Value> {
            Err(soulshale_plugin_host::v2::Error::unsupported())
        }
        fn name(
            &self,
            _: soulshale_abi::Uuid,
        ) -> soulshale_plugin_host::v2::Result<std::string::String> {
            Err(soulshale_plugin_host::v2::Error::unsupported())
        }
        fn passengers(
            &self,
            _: soulshale_abi::Uuid,
            _: &mut dyn for<'a> FnMut(&'a soulshale_abi::Uuid),
        ) -> soulshale_plugin_host::v2::Result<()> {
            Err(soulshale_plugin_host::v2::Error::unsupported())
        }
        fn vehicle(
            &self,
            _: soulshale_abi::Uuid,
        ) -> soulshale_plugin_host::v2::Result<soulshale_abi::Uuid> {
            Err(soulshale_plugin_host::v2::Error::unsupported())
        }
        fn attribute(
            &self,
            _: soulshale_abi::Uuid,
            _: u32,
        ) -> soulshale_plugin_host::v2::Result<soulshale_abi::v2::entities::AttributeValue>
        {
            Err(soulshale_plugin_host::v2::Error::unsupported())
        }
        fn modifiers(
            &self,
            _: soulshale_abi::Uuid,
            _: u32,
            _: &mut dyn for<'a> FnMut(&'a soulshale_abi::v2::entities::AttributeModifier),
        ) -> soulshale_plugin_host::v2::Result<()> {
            Err(soulshale_plugin_host::v2::Error::unsupported())
        }
        fn nbt(
            &self,
            _: soulshale_abi::Uuid,
        ) -> soulshale_plugin_host::v2::Result<std::string::String> {
            Err(soulshale_plugin_host::v2::Error::unsupported())
        }
        fn viewers(
            &self,
            _: soulshale_abi::Uuid,
            _: &mut dyn for<'a> FnMut(&'a soulshale_abi::Uuid),
        ) -> soulshale_plugin_host::v2::Result<()> {
            Err(soulshale_plugin_host::v2::Error::unsupported())
        }
    }

    impl v2::EntitiesWrite for FakeWorld {
        fn spawn(&mut self, _world: WorldHandle, spec: &SpawnSpec) -> v2::Result<Uuid> {
            let kind = keys::require(spec.kind)?;
            // SAFETY: the plugin's string is valid for the call.
            let text = unsafe { std::slice::from_raw_parts(spec.nbt.ptr, spec.nbt.len) };
            let nbt =
                soulshale_nbt::snbt::parse_compound(std::str::from_utf8(text).unwrap()).unwrap();
            let glowing = nbt.get("Glowing").is_some();
            let pos = [spec.pos.x, spec.pos.y, spec.pos.z];
            self.changes
                .push(format!("spawn {kind} {pos:?} glowing={glowing}"));
            Ok(Uuid::from_u128(42))
        }

        fn set(&mut self, _entity: Uuid, prop: u32, value: &Value) -> v2::Result<()> {
            self.changes.push(format!("prop {prop} {}", value.f));
            Ok(())
        }

        fn set_name(&mut self, entity: Uuid, name: Text<'_>) -> v2::Result<()> {
            let name = (!name.as_str().is_empty()).then(|| name.as_str().to_owned());
            self.changes
                .push(format!("name {} {name:?}", entity.to_u128()));
            Ok(())
        }

        fn add_modifier(
            &mut self,
            entity: Uuid,
            attribute: Key,
            modifier: &AttributeModifier,
        ) -> v2::Result<()> {
            // SAFETY: the plugin's string is valid for the call.
            let id = unsafe { std::slice::from_raw_parts(modifier.id.ptr, modifier.id.len) };
            let id = std::str::from_utf8(id).map_err(|_| v2::Error::invalid("not UTF-8"))?;
            let id = persistent::key(id)?;
            let change = Some((modifier.amount, modifier.operation));
            self.changes.push(format!(
                "modifier {} {} {id} {change:?}",
                entity.to_u128(),
                keys::require(attribute)?
            ));
            Ok(())
        }

        fn add_effect(&mut self, _entity: Uuid, effect: &EffectSpec) -> v2::Result<()> {
            self.changes.push(format!(
                "effect {} {}",
                keys::require(effect.effect)?,
                effect.duration_ticks
            ));
            Ok(())
        }

        fn set_data(&mut self, entity: Uuid, key: &str, value: &DataValue) -> v2::Result<()> {
            if entity.to_u128() != PLAYER {
                return Err(v2::Error::not_found("no such entity"));
            }
            let key = persistent::key(key)?;
            self.data.insert(key, persistent::to_tag(value)?);
            Ok(())
        }

        fn remove_data(&mut self, entity: Uuid, key: &str) -> v2::Result<()> {
            if entity.to_u128() != PLAYER {
                return Err(v2::Error::not_found("no such entity"));
            }
            let key = persistent::key(key)?;
            self.data.remove(&key);
            Ok(())
        }
    }
    soulshale_plugin_host::unsupported!(
        soulshale_abi::soulshale_inventories,
        soulshale_abi::v2::inventories,
        global,
        v2::InventoriesGlobal,
        FakeServer
    );
    soulshale_plugin_host::unsupported!(
        soulshale_abi::soulshale_inventories,
        soulshale_abi::v2::inventories,
        read,
        v2::InventoriesRead,
        FakeWorld
    );
    impl v2::InventoriesWrite for FakeWorld {
        fn give(&mut self, _: Uuid, stack: ItemStack) -> v2::Result<()> {
            let item = stack_of(stack)?;
            self.changes
                .push(format!("give {}", snbt::to_string(&Tag::Compound(item))));
            Ok(())
        }

        fn open_menu(&mut self, player: Uuid, spec: &MenuSpec) -> v2::Result<u32> {
            assert_eq!(player.to_u128(), super::super::PLAYER);
            // SAFETY: the host passes strings and items valid for the call.
            let (menu_type, items) = unsafe {
                (
                    v2::generate::str_arg(spec.menu_type)?,
                    v2::generate::items_arg(spec.items),
                )
            };
            self.changes.push(format!("menu {menu_type}"));
            let mut list = Vec::new();
            for item in items {
                let mut c = Compound::new();
                c.insert(
                    "Slot".to_owned(),
                    Tag::Byte(i8::try_from(item.slot).unwrap()),
                );
                for (k, v) in stack_of(item.stack)?.iter() {
                    c.insert(k.to_owned(), v.clone());
                }
                list.push(Tag::Compound(c));
            }
            self.menu_items = snbt::to_string(&Tag::List(soulshale_nbt::List(list)));
            Ok(3)
        }

        fn close_menu(&mut self, _: Uuid) -> v2::Result<()> {
            self.changes.push("close menu".to_owned());
            Ok(())
        }
    }
    soulshale_plugin_host::unsupported!(
        soulshale_abi::soulshale_players,
        soulshale_abi::v2::players,
        read,
        v2::PlayersRead,
        FakeWorld
    );
    impl v2::PlayersWrite for FakeWorld {}
    soulshale_plugin_host::unsupported!(
        soulshale_abi::soulshale_recipes,
        soulshale_abi::v2::recipes,
        read,
        v2::RecipesRead,
        FakeWorld
    );
    impl v2::RecipesWrite for FakeWorld {}
    soulshale_plugin_host::unsupported!(
        soulshale_abi::soulshale_advancements,
        soulshale_abi::v2::advancements,
        read,
        v2::AdvancementsRead,
        FakeWorld
    );
    soulshale_plugin_host::unsupported!(
        soulshale_abi::soulshale_advancements,
        soulshale_abi::v2::advancements,
        global,
        v2::AdvancementsGlobal,
        FakeServer
    );
    soulshale_plugin_host::unsupported!(
        soulshale_abi::soulshale_recipes,
        soulshale_abi::v2::recipes,
        global,
        v2::RecipesGlobal,
        FakeServer
    );
    impl v2::WorldsWrite for FakeWorld {}

    impl Owned for FakeWorld {
        fn handle(&self) -> WorldHandle {
            WorldHandle {
                index: 0,
                generation: 0,
            }
        }

        fn owns(&self, subject: &Subject) -> bool {
            match *subject {
                Subject::Entity(entity) => entity.to_u128() == PLAYER,
                Subject::World(_) | Subject::Block(..) => true,
            }
        }
    }
}

#[path = "example_world.rs"]
mod v2_world_fakes;
