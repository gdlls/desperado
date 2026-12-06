//! The block log's inspector mode (`/soul inspect`, #668): while it is on, hitting or using a
//! block changes nothing; the block is noted for the server to show its history.

use soulshale_base::BlockPos;

use super::Connection;
use crate::player::play::PlayContext;

/// Blocks one player may have looked up per tick.
const MAX_PER_TICK: usize = 4;

/// The inspector state of a connection.
#[derive(Debug, Default)]
pub struct Inspector {
    /// Inspector mode is on.
    pub on: bool,
    /// The blocks clicked since the server last took them.
    pub clicked: Vec<BlockPos>,
}

impl Connection {
    /// A click on `pos` (and the block `also` the client may have predicted a placement at)
    /// in inspector mode: the client's prediction is undone, the action acknowledged, and a
    /// click that `asks` notes the block.
    pub(super) fn inspect_click(
        &mut self,
        play: &mut PlayContext<'_>,
        pos: BlockPos,
        also: Option<BlockPos>,
        sequence: i32,
        asks: bool,
    ) {
        let sink = self.sink.as_ref();
        for at in std::iter::once(pos).chain(also) {
            crate::player::play::block_update(sink, &*play.level, at);
        }
        if also.is_some() {
            play.inventory.send_all(sink);
        }
        self.play.ack_up_to = self.play.ack_up_to.max(sequence);
        if asks && self.inspector.clicked.len() < MAX_PER_TICK {
            self.inspector.clicked.push(pos);
        }
    }
}
