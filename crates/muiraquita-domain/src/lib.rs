pub mod bridge;
pub mod iiab;
pub mod indieauth;
pub mod jf2;
pub mod microsub;
pub mod ports;

pub use iiab::*;
pub use indieauth::*;
pub use jf2::*;
pub use microsub::*;
pub use ports::*;

/// O modelo universal de mensagens é o Tekó (pin exato no
/// `muiraquita-domain`): os tipos são re-exportados aqui para os
/// consumidores do domain os usarem por um caminho só.
pub use teko::{
    Author, CoreError, EntryType, EntryValidator, InteractionContext, MediaAttachment, MediaKind,
    Protocol, UniversalEntry, UniversalReaction, Visibility,
};
