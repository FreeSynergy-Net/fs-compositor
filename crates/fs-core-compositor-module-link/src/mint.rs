//! The stamp of the handshake: the host's `Mint` over the [`Minter`] port of this crate.
//!
//! Pattern: Adapter (host `Mint` -> `Minter`), one use per connection; it remembers that the minter gave none.
//!
//! Written with AI help (Claude Sonnet 5.5).

use fs_core_compositor_sources::{Caller, ModuleName};
use fs_core_connector::Signed;
use fs_core_module::run::Mint;
use fs_core_value::{CheckedName as _, ModuleName as HostName};

use crate::ports::{MintRequest, Minter};

/// Gives the module host a stamp for the hello of one connection.
pub(crate) struct HelloMint<'a> {
    pub(crate) minter: &'a dyn Minter,
    pub(crate) caller: &'a Caller,
    pub(crate) module: &'a ModuleName,
}

impl Mint for HelloMint<'_> {
    fn mint(&self, connection: &[u8; 16], module: &HostName) -> Option<Signed> {
        // the host names the module it dials; it must be the one this connection is for
        if module.as_str() != self.module.as_str() {
            return None;
        }
        self.minter
            .mint(&MintRequest {
                subject: self.caller.subject.clone(),
                actor: self.caller.actor.clone(),
                audience: self.module.clone(),
                connection: *connection,
            })
            .ok()
    }
}
