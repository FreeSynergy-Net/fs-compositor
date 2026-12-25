//! The `page` word: the call of one page of a form and the reading of the answer.
//!
//! Pattern: Codec (bytes in, bytes out; the answer is checked to be a page before it is handed on, never trusted).
//!
//! Written with AI help (Claude Sonnet 5.5).

use capnp::message::{Builder, ReaderOptions};
use fs_core_contract::module_capnp::module::{page_params, page_results};
use fs_core_contract::{Answer, Word, encode_call, split_answer};

/// The call of one page of `form` (`name@version`) from `cursor` (empty = the start). The scope and the condition stay empty: every
/// record the asker may see; the module's own page size.
pub(crate) fn call(form: &str, cursor: &[u8]) -> Vec<u8> {
    let mut message = Builder::new_default();
    {
        let mut root = message.init_root::<page_params::Builder<'_>>();
        root.set_form(form);
        root.set_limit(0);
        root.reborrow().init_cursor().set_opaque(cursor);
    }
    let mut bytes = Vec::new();
    // writing into a vector cannot fail
    let _ = capnp::serialize::write_message(&mut bytes, &message);
    encode_call(Word::Page, &bytes)
}

/// One page as the module answered it.
pub(crate) struct Answered {
    /// The results message as the module wrote it (checked to hold a page).
    pub(crate) message: Vec<u8>,
    /// The cursor of the next page; empty at the end.
    pub(crate) next: Vec<u8>,
}

/// Why an answer is no page.
pub(crate) struct NotAPage;

/// Reads the answer body of a `page` call.
pub(crate) fn read(body: &[u8]) -> Result<Answered, NotAPage> {
    let Ok(Answer::Ok(message)) = split_answer(body) else {
        return Err(NotAPage);
    };
    let reader = capnp::serialize::read_message(&mut &message[..], ReaderOptions::new())
        .map_err(|_| NotAPage)?;
    let results = reader
        .get_root::<page_results::Reader<'_>>()
        .map_err(|_| NotAPage)?;
    let page = results.get_page().map_err(|_| NotAPage)?;
    let next = page
        .get_next()
        .and_then(fs_core_contract::common_capnp::cursor::Reader::get_opaque)
        .map_err(|_| NotAPage)?;
    Ok(Answered {
        message: message.to_vec(),
        next: next.to_vec(),
    })
}
