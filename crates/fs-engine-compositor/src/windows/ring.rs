//! The sequence and the bounded ring of events of ONE subject, and the moment of the subject's last word.
//!
//! Pattern: Observer (pull form: a cursor over a bounded ring; an old cursor is an `event-gap`, never a silent loss).
//!
//! Written with AI help (Claude Sonnet 5.5).

use std::collections::VecDeque;

use fs_engine_compositor_contract::{
    EngineCode, EngineEvent, EngineRefusal, EventBatch, EventCursor, refuse,
};

use fs_core_value::ObjectId;

use super::ports::Moment;

/// One subject's events. The cursor counts only this subject's events.
#[derive(Debug)]
pub(crate) struct SubjectRing {
    events: VecDeque<EngineEvent>,
    /// The number of the oldest event still kept (the cursor of the first event of the ring).
    oldest: u64,
    /// The moment of the subject's last word (any word counts).
    pub(crate) last_word: Moment,
    /// The nonce of this subject state (given by the injected source when the ring is made); part of every window id of the subject.
    nonce: u64,
    /// The sequence of the next window id of this subject (never shared with other subjects).
    next_window: u64,
}

impl SubjectRing {
    pub(crate) fn new(now: Moment, nonce: u64) -> Self {
        Self {
            events: VecDeque::new(),
            oldest: 0,
            last_word: now,
            nonce,
            next_window: 0,
        }
    }

    /// The next window id of this subject: its nonce and its own sequence, so the id says nothing about other subjects.
    ///
    /// # Errors
    /// `not-ready` when no valid id can be made (the sequence of the subject is used up); the compositor never panics on open.
    pub(crate) fn next_window_id(&mut self) -> Result<ObjectId, EngineRefusal> {
        self.next_window += 1;
        window_id(self.nonce, self.next_window)
    }

    pub(crate) fn publish(&mut self, event: EngineEvent, size: usize) {
        self.events.push_back(event);
        while self.events.len() > size {
            self.events.pop_front();
            self.oldest += 1;
        }
    }

    pub(crate) fn since(&self, since: EventCursor) -> Result<EventBatch, EngineRefusal> {
        let newest = self.oldest + self.events.len() as u64;
        if since.number() < self.oldest {
            return Err(refuse(EngineCode::EventGap)
                .with_number("since", since.number())
                .with_number("oldest", self.oldest));
        }
        if since.number() > newest {
            return Err(refuse(EngineCode::EventCursorBad)
                .with_number("since", since.number())
                .with_number("newest", newest));
        }
        let skip = usize::try_from(since.number() - self.oldest).unwrap_or(usize::MAX);
        Ok(EventBatch {
            events: self.events.iter().skip(skip).cloned().collect(),
            next: EventCursor::at(newest),
        })
    }
}

/// The sequence numbers an id can carry: the two top bits of the sequence field are the UUID variant.
const SEQUENCE_LIMIT: u64 = 1 << 62;

/// The id of the window `sequence` of the subject state `nonce`: a UUID as RFC 9562 defines it. The nonce fills the first eight bytes, with
/// the version nibble 7 taking four bits of it; the sequence fills the last eight, with the variant bits `10` taking its two top bits.
///
/// # Errors
/// `not-ready` when `sequence` does not fit below the variant bits, or when the value crate refuses the bytes.
pub(crate) fn window_id(nonce: u64, sequence: u64) -> Result<ObjectId, EngineRefusal> {
    if sequence >= SEQUENCE_LIMIT {
        return Err(refuse(EngineCode::NotReady));
    }
    let mut bytes = [0_u8; 16];
    bytes[..8].copy_from_slice(&nonce.to_be_bytes());
    bytes[8..].copy_from_slice(&sequence.to_be_bytes());
    bytes[6] = (bytes[6] & 0x0f) | 0x70;
    bytes[8] = (bytes[8] & 0x3f) | 0x80;
    ObjectId::from_bytes(bytes).map_err(|_| refuse(EngineCode::NotReady))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ids_are_rfc_9562_version_7_with_the_variant_bits() {
        for nonce in [0, 1, u64::MAX, 0x0123_4567_89ab_cdef] {
            for sequence in [1, 2, 255, 256, (1 << 62) - 1] {
                let id = window_id(nonce, sequence).unwrap();
                let bytes = id.as_bytes();
                assert_eq!(bytes[6] >> 4, 7, "version nibble");
                assert_eq!(bytes[8] >> 6, 0b10, "variant bits");
            }
        }
    }

    #[test]
    fn a_sequence_that_does_not_fit_is_a_refusal_not_a_panic() {
        let refused = window_id(1, 1 << 62).unwrap_err();
        assert_eq!(refused.code(), EngineCode::NotReady);
        assert!(window_id(1, u64::MAX).is_err());
        let mut ring = SubjectRing::new(Moment::default(), 7);
        ring.next_window = (1 << 62) - 1;
        assert!(ring.next_window_id().is_err());
    }

    #[test]
    fn different_sequences_and_nonces_give_different_ids() {
        let first = window_id(1, 1).unwrap();
        assert_ne!(first, window_id(1, 2).unwrap());
        assert_ne!(first, window_id(2, 1).unwrap());
    }
}
