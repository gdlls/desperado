use super::*;

fn temp_dir(name: &str) -> PathBuf {
    let dir =
        std::env::temp_dir().join(format!("soulshale-blocklog-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    dir
}

fn player(name: &str, uuid: u128) -> Actor {
    Actor::Player {
        uuid,
        name: name.to_owned(),
    }
}

fn entry(time_ms: i64, pos: [i32; 3], actor: Actor, old: &str, new: &str) -> Entry {
    Entry {
        time_ms,
        pos,
        action: if new == "minecraft:air" {
            Action::Break
        } else {
            Action::Place
        },
        actor,
        old: old.to_owned(),
        new: new.to_owned(),
        old_nbt: None,
        new_nbt: None,
        amount: 0,
    }
}

fn all(log: &Log, filter: &Filter) -> Vec<Entry> {
    let mut out = Vec::new();
    log.for_each(filter, |e| out.push(e)).unwrap();
    out.sort_by_key(|e| (e.time_ms, e.pos));
    out
}

#[test]
fn entries_round_trip_and_filter() {
    let dir = temp_dir("round-trip");
    let mut log = Log::new(dir.clone());
    let alice = player("Alice", 7);
    let mut chest = entry(
        1_000,
        [-600, 64, 5],
        alice.clone(),
        "minecraft:chest[facing=north]",
        "minecraft:air",
    );
    chest.old_nbt = Some(vec![10, 0, 0, 0]);
    let mut put = entry(
        1_500,
        [3, 70, 3],
        alice.clone(),
        "minecraft:diamond",
        "minecraft:diamond",
    );
    put.action = Action::Container;
    put.amount = -12;
    put.old_nbt = Some(vec![1, 2, 3]);
    let entries = vec![
        chest.clone(),
        put.clone(),
        entry(
            2_000,
            [10, 64, 10],
            Actor::Cause("creeper".into()),
            "minecraft:stone",
            "minecraft:air",
        ),
        entry(
            3_000,
            [10, 64, 10],
            player("Bob", 9),
            "minecraft:air",
            "minecraft:oak_planks",
        ),
    ];
    log.append(&entries[..2]).unwrap();
    log.append(&entries[2..]).unwrap();
    assert_eq!(all(&log, &Filter::default()), entries);

    let by_alice = Filter {
        actors: vec![ActorMatch {
            uuid: Some(7),
            name: "alice".into(),
        }],
        ..Filter::default()
    };
    assert_eq!(all(&log, &by_alice), vec![chest.clone(), put]);
    let creeper = Filter {
        actors: vec![ActorMatch {
            uuid: None,
            name: "#Creeper".into(),
        }],
        ..Filter::default()
    };
    assert_eq!(all(&log, &creeper).len(), 1);
    let near = Filter {
        area: Some(([0, 0, 0], [20, 100, 20])),
        since_ms: Some(1_200),
        actions: Action::Break.bit(),
        ..Filter::default()
    };
    assert_eq!(all(&log, &near), vec![entries[2].clone()]);
    let chests = Filter {
        blocks: vec!["minecraft:chest".into()],
        ..Filter::default()
    };
    assert_eq!(all(&log, &chests), vec![chest]);
    let _ = fs::remove_dir_all(dir);
}

#[test]
fn torn_and_damaged_frames_are_skipped() {
    let dir = temp_dir("torn");
    let mut log = Log::new(dir.clone());
    let a = entry(
        1,
        [1, 1, 1],
        player("A", 1),
        "minecraft:air",
        "minecraft:dirt",
    );
    let b = entry(
        2,
        [2, 1, 1],
        player("A", 1),
        "minecraft:air",
        "minecraft:dirt",
    );
    log.append(std::slice::from_ref(&a)).unwrap();
    let path = region_file(&dir, 1, 1);
    let good = fs::metadata(&path).unwrap().len();
    // A crash in the middle of the next frame.
    let mut file = OpenOptions::new().append(true).open(&path).unwrap();
    file.write_all(&MAGIC).unwrap();
    file.write_all(&[200, 0, 0, 0, 1, 2]).unwrap();
    drop(file);
    assert_eq!(all(&log, &Filter::default()), vec![a.clone()]);
    // The next run cuts it before appending.
    let mut log = Log::new(dir.clone());
    log.append(std::slice::from_ref(&b)).unwrap();
    assert_eq!(all(&log, &Filter::default()), vec![a.clone(), b.clone()]);
    // A flipped byte in the first frame's payload: that frame is skipped, the next one read.
    let mut bytes = fs::read(&path).unwrap();
    bytes[usize::try_from(good).unwrap() - 1] ^= 0xff;
    fs::write(&path, bytes).unwrap();
    assert_eq!(all(&log, &Filter::default()), vec![b]);
    let _ = fs::remove_dir_all(dir);
}

#[test]
fn prune_drops_old_frames_and_keeps_the_size() {
    let dir = temp_dir("prune");
    let mut log = Log::new(dir.clone());
    for t in 0..10 {
        let x = i32::try_from(t).unwrap() * 600;
        let e = entry(
            t * 1000,
            [x, 0, 0],
            player("A", 1),
            "minecraft:air",
            "minecraft:dirt",
        );
        log.append(&[e]).unwrap();
    }
    let pruned = log.prune(Some(3_000), 0).unwrap();
    assert_eq!(pruned.entries, 3);
    assert_eq!(all(&log, &Filter::default()).len(), 7);
    let size = log.size();
    let pruned = log.prune(None, size / 2).unwrap();
    assert!(pruned.entries >= 3, "{pruned:?}");
    assert!(log.size() <= size / 2);
    let left = all(&log, &Filter::default());
    assert_eq!(
        left.last().map(|e| e.time_ms),
        Some(9_000),
        "the newest stay"
    );
    let _ = fs::remove_dir_all(dir);
}
