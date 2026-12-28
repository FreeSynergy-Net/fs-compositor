//! The type [`Compositor`]: the table, the limits and the ports (bundled by the trait [`Ports`]), behind one shared handle; and
//! [`StampedView`], the compositor as one stamp sees it (the type that implements `Engine`).
//!
//! Pattern: Facade. The stamp is chosen by the view a caller takes ([`Compositor::as_delegated`], [`Compositor::as_subject`] or
//! [`Compositor::as_plain_starter`]); the real verified stamp of `fs-core-connector` replaces the constructors when it exists.
//!
//! Written with AI help (Claude Sonnet 5.5).

use std::marker::PhantomData;
use std::sync::{Arc, Mutex, MutexGuard};

use fs_core_value::PersonRef;
use fs_engine_compositor_contract::{ActorRef, EngineCode, EngineRefusal, refuse};

use super::actor::Actor;
use super::limits::CompositorLimits;
use crate::compose::{BlockSupport, ComposeSettings};
use fs_engine_compositor_sources::ModuleLink;

use super::action::ActionSink;
use super::connection::Drawer;
use super::ports::{Clock, DescriptionSource, Door, NonceSource, Views};
use super::table::Table;

/// The set of ports one compositor is built from (a bundle of associated types, so the compositor has ONE type parameter).
pub trait Ports: 'static {
    /// The owner of descriptions.
    type Descriptions: DescriptionSource;
    /// The door.
    type Door: Door;
    /// The clock.
    type Clock: Clock;
    /// The connection to the engine.
    type Draw: Drawer;
    /// The module connection (reads of records, bound to the window).
    type Link: ModuleLink + Send + Sync;
    /// The hand-off of actions.
    type Sink: ActionSink;
    /// The source of nonces for window ids.
    type Ids: NonceSource;
    /// The live views.
    type Views: Views;
}

/// The default bundle: the eight ports as plain type parameters.
pub struct PortSet<D, G, C, W, L, S, I, V>(
    PhantomData<D>,
    PhantomData<G>,
    PhantomData<C>,
    PhantomData<W>,
    PhantomData<L>,
    PhantomData<S>,
    PhantomData<I>,
    PhantomData<V>,
);

impl<D, G, C, W, L, S, I, V> Ports for PortSet<D, G, C, W, L, S, I, V>
where
    D: DescriptionSource + 'static,
    G: Door + 'static,
    C: Clock + 'static,
    W: Drawer + 'static,
    L: ModuleLink + Send + Sync + 'static,
    S: ActionSink + 'static,
    I: NonceSource + 'static,
    V: Views + 'static,
{
    type Descriptions = D;
    type Door = G;
    type Clock = C;
    type Draw = W;
    type Link = L;
    type Sink = S;
    type Ids = I;
    type Views = V;
}

/// The port values a compositor is built from.
pub struct Parts<P: Ports> {
    /// The owner of descriptions.
    pub descriptions: P::Descriptions,
    /// The door.
    pub door: P::Door,
    /// The clock.
    pub clock: P::Clock,
    /// The connection to the engine.
    pub draw: P::Draw,
    /// The module connection.
    pub link: P::Link,
    /// The hand-off of actions.
    pub sink: P::Sink,
    /// The source of nonces for window ids.
    pub ids: P::Ids,
    /// The live views.
    pub views: P::Views,
}

pub(crate) struct Shared<P: Ports> {
    pub(crate) descriptions: P::Descriptions,
    pub(crate) door: P::Door,
    pub(crate) clock: P::Clock,
    pub(crate) draw: P::Draw,
    pub(crate) link: P::Link,
    pub(crate) sink: P::Sink,
    pub(crate) ids: P::Ids,
    pub(crate) views: P::Views,
    pub(crate) limits: CompositorLimits,
    pub(crate) settings: ComposeSettings,
    pub(crate) supported: BlockSupport,
    table: Mutex<Table>,
}

/// The compositor of one person session: ONE table of windows for all subjects, generic over its ports. Clone it freely: all clones
/// and all views share the same table.
pub struct Compositor<P: Ports> {
    pub(crate) shared: Arc<Shared<P>>,
}

impl<P: Ports> Clone for Compositor<P> {
    fn clone(&self) -> Self {
        Self {
            shared: Arc::clone(&self.shared),
        }
    }
}

impl<P: Ports> std::fmt::Debug for Compositor<P> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.debug_struct("Compositor").finish_non_exhaustive()
    }
}

impl<P: Ports> Compositor<P> {
    /// A compositor with an empty table, its ports, its limits and its compose settings. The blocks the engine can draw are asked once,
    /// here.
    #[must_use]
    pub fn new(parts: Parts<P>, limits: CompositorLimits, settings: ComposeSettings) -> Self {
        let supported = BlockSupport::from_capabilities(&parts.draw.capabilities());
        Self {
            shared: Arc::new(Shared {
                descriptions: parts.descriptions,
                door: parts.door,
                clock: parts.clock,
                draw: parts.draw,
                link: parts.link,
                sink: parts.sink,
                ids: parts.ids,
                views: parts.views,
                limits,
                settings,
                supported,
                table: Mutex::new(Table::default()),
            }),
        }
    }

    /// The view of the delegated stamp whose subject is `person` and whose actor is `actor`.
    #[must_use]
    pub fn as_delegated(&self, person: PersonRef, actor: Actor) -> StampedView<P> {
        StampedView {
            compositor: self.clone(),
            stamp: Stamp::Delegated { person, actor },
        }
    }

    /// The view of the delegated stamp of `person` acting through the ordinary starter ([`Actor::starter`]).
    #[must_use]
    pub fn as_subject(&self, person: PersonRef) -> StampedView<P> {
        self.as_delegated(person, Actor::starter())
    }

    /// The view of the plain stamp of the starter (no subject): no window opens with it.
    #[must_use]
    pub fn as_plain_starter(&self) -> StampedView<P> {
        StampedView {
            compositor: self.clone(),
            stamp: Stamp::PlainStarter,
        }
    }

    /// How many subjects have their ring kept now (a diagnostic of the bound; rings of quiet subjects without windows are dropped).
    #[must_use]
    pub fn ring_count(&self) -> usize {
        self.lock().ring_count()
    }

    pub(crate) fn lock(&self) -> MutexGuard<'_, Table> {
        self.shared
            .table
            .lock()
            .expect("the table lock is never poisoned")
    }
}

/// The stamp a view acts with.
#[derive(Clone, Debug)]
pub(crate) enum Stamp {
    Delegated { person: PersonRef, actor: Actor },
    PlainStarter,
}

/// The compositor as one stamp sees it; it implements `Engine`.
pub struct StampedView<P: Ports> {
    pub(crate) compositor: Compositor<P>,
    pub(crate) stamp: Stamp,
}

impl<P: Ports> Clone for StampedView<P> {
    fn clone(&self) -> Self {
        Self {
            compositor: self.compositor.clone(),
            stamp: self.stamp.clone(),
        }
    }
}

impl<P: Ports> StampedView<P> {
    /// The subject of the stamp, or `delegation-required` for the plain stamp of the starter.
    pub(crate) fn subject(&self) -> Result<ActorRef, EngineRefusal> {
        self.parts().map(|(subject, _)| subject)
    }

    /// The subject and the actor of the stamp, or `delegation-required` for the plain stamp of the starter.
    pub(crate) fn parts(&self) -> Result<(ActorRef, Actor), EngineRefusal> {
        match &self.stamp {
            Stamp::Delegated { person, actor } => Ok((ActorRef(person.clone()), actor.clone())),
            Stamp::PlainStarter => Err(refuse(EngineCode::DelegationRequired)),
        }
    }
}
