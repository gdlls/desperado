//! Verify mode of the tiled entity rounds: tile jobs on one thread and on several threads end
//! in the same world ([`soulshale_test::zone_identity`]).

#[test]
fn zone_identity_four_tiles() {
    let summary = soulshale_test::zone_identity::check(200).unwrap_or_else(|e| panic!("{e}"));
    println!("{summary}");
}
