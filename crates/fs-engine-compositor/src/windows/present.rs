//! Presenting a window: read the records of its sources through the module link (bound to the window), compose the scene, draw it on
//! the surface of the window. A source the border does not admit, or cannot reach, shows no records (the window still opens); a
//! failure to compose or draw refuses the word with `compose-failed` and the reason.
//!
//! Pattern: Template (read, compose, draw; each step is a port or the pure function).
//!
//! Written with AI help (Claude Sonnet 5.5).

use fs_core_code::ErrorCode;
use fs_core_engine_contract::{DrawTarget, Frame};
use fs_engine_compositor_contract::{
    ActorRef, EngineCode, EngineEvent, EngineRefusal, WindowRef, WindowState, refuse,
};
use fs_engine_compositor_sources::{Caller, FormData, ModuleName, Wanted, WindowId, read_forms};

use super::actor::{Actor, ActorKind};
use super::compositor::{Ports, StampedView};
use super::connection::Drawer;
use super::ports::{DescriptionSource, Resolved, Views};
use super::table::Drawn;
use crate::compose::{ComposeInput, Composed, LiveTexts, compose, source_form, view_names};
use crate::description::Description;

fn failed(reason: &str) -> EngineRefusal {
    refuse(EngineCode::ComposeFailed).with_text("reason", reason)
}

/// The module a source reads: the word of its contract before the `@` (`capture@>=0.0.1` is the module `capture`).
fn module_of(contract: &str) -> Option<ModuleName> {
    ModuleName::parse(contract.split('@').next().unwrap_or(contract)).ok()
}

/// The caller of a word for the sources port: the person of the stamp and the actor of THIS word (kind and name, so a starter and an AI
/// seat of the same name are different callers).
fn caller_of(subject: &ActorRef, actor: &Actor) -> Caller {
    let kind = match actor.kind() {
        ActorKind::Ai => "ai",
        ActorKind::Starter => "starter",
    };
    Caller {
        subject: fs_engine_compositor_sources::Subject(subject.0.id.canonical()),
        actor: fs_engine_compositor_sources::Actor(format!("{kind}:{}", actor.name().as_str())),
    }
}

/// What storing a new `Drawn` also does, under the same lock.
pub(super) enum Commit {
    /// Nothing more.
    Keep,
    /// The window moved to this state (and a `WindowMoved` event is published).
    Moved(WindowState),
    /// The window comes to the front.
    Raised,
}

impl<P: Ports> StampedView<P> {
    /// The forms of every source of the description that the border admits for `window`.
    fn read_sources(
        &self,
        description: &Description,
        window: WindowRef,
        caller: &Caller,
    ) -> Vec<FormData> {
        use fs_engine_compositor_sources::ModuleLink;
        let shared = &self.compositor.shared;
        let id = WindowId(window.0);
        let admitted = shared.link.admitted(&id, caller);
        let mut forms = Vec::new();
        for source in &description.sources {
            let (Some(module), Some(form)) =
                (module_of(source.contract.as_str()), source_form(source))
            else {
                continue;
            };
            if !admitted.iter().any(|a| a.module == module) {
                continue;
            }
            let Ok(connection) =
                shared
                    .link
                    .connect(&id, caller, &module, shared.limits.source_limits())
            else {
                continue;
            };
            if let Ok(read) = read_forms(&*connection, &Wanted::new(id, caller.clone(), vec![form]))
            {
                forms.extend(read);
            }
        }
        forms
    }

    /// Composes the window of `state` (no engine is asked): the scene and the private routes, and whether the AI mark is on.
    pub(super) fn compose_for(
        &self,
        window: WindowRef,
        state: &WindowState,
        actor: &Actor,
        marked: bool,
    ) -> Result<(Composed, bool), EngineRefusal> {
        let shared = &self.compositor.shared;
        let Resolved {
            description,
            identity,
        } = shared.descriptions.description(&state.frontend)?;
        // The AI mark follows every word in the window: once an AI acted, the window is marked until it closes.
        let marked = marked || actor.kind() == ActorKind::Ai;
        let caller = caller_of(&self.subject()?, actor);
        let forms = self.read_sources(&description, window, &caller);
        let views = description
            .pages
            .first()
            .map_or_else(LiveTexts::none, |page| {
                view_names(page)
                    .into_iter()
                    .fold(LiveTexts::none(), |texts, name| {
                        match shared.views.text(&caller, &name) {
                            Some(shown) => texts.with(name, shown),
                            None => texts,
                        }
                    })
            });
        // The menu state of a window that is in the table (a window being opened has none yet).
        let mut menu = self
            .compositor
            .lock()
            .windows
            .get(&window)
            .map(|owned| owned.menu.clone())
            .unwrap_or_default();
        // the language of the texts follows the live language when the views know one
        let followed;
        let settings = match shared.views.language(&caller) {
            Some(language) => {
                followed = shared.settings.clone().with_language(language);
                &followed
            }
            None => &shared.settings,
        };
        let compose_with = |menu: &crate::compose::MenuState| {
            compose(&ComposeInput {
                menu,
                description: &description,
                page: 0,
                forms: &forms,
                views: &views,
                supported: &shared.supported,
                size: state.size,
                data: state.data,
                face: &identity,
                actor: if marked {
                    ActorKind::Ai
                } else {
                    ActorKind::Starter
                },
                settings,
            })
            .map_err(|r| failed(r.code().as_str()))
        };
        let mut composed = compose_with(&menu)?;
        // A selection whose record is no longer drawn (a new state, a refreshed list, another page) goes: the window never offers a line
        // that would act on a record the person cannot see. The scene is composed again without it (its lines are disabled).
        if menu
            .selection
            .as_ref()
            .is_some_and(|record| !composed.draws(record))
        {
            menu.selection = None;
            menu.selected = false;
            if let Some(owned) = self.compositor.lock().windows.get_mut(&window) {
                owned.menu.selection = None;
                owned.menu.selected = false;
            }
            composed = compose_with(&menu)?;
        }
        Ok((composed, marked))
    }

    /// Composes and draws the window of `state`; `target` is its surface (`None`: a new one). On a failure a new surface is forgotten. Answers what
    /// the window keeps and the frame the engine drew.
    pub(super) fn present(
        &self,
        window: WindowRef,
        state: &WindowState,
        actor: &Actor,
        target: Option<DrawTarget>,
        marked: bool,
    ) -> Result<(Drawn, Frame), EngineRefusal> {
        let (composed, marked) = self.compose_for(window, state, actor, marked)?;
        self.draw_composed(target, composed, marked)
    }

    /// Draws a composed window on `target` (`None`: a new surface, forgotten again when the engine refuses).
    pub(super) fn draw_composed(
        &self,
        target: Option<DrawTarget>,
        composed: Composed,
        marked: bool,
    ) -> Result<(Drawn, Frame), EngineRefusal> {
        let shared = &self.compositor.shared;
        let fresh = target.is_none();
        let target = target.unwrap_or_else(|| shared.draw.open_target());
        match shared.draw.draw(target, composed.scene()) {
            Ok(frame) => Ok((
                Drawn {
                    target,
                    composed,
                    marked,
                },
                frame,
            )),
            Err(refusal) => {
                if fresh {
                    shared.draw.forget(target);
                }
                Err(failed(refusal.code().as_str()))
            }
        }
    }

    /// Draws `state` off screen on a surface that is forgotten again; the frame is the answer.
    pub(super) fn present_once(
        &self,
        window: WindowRef,
        state: &WindowState,
        actor: &Actor,
    ) -> Result<Frame, EngineRefusal> {
        let (drawn, frame) = self.present(window, state, actor, None, false)?;
        self.compositor.shared.draw.forget(drawn.target);
        Ok(frame)
    }

    /// Stores a freshly drawn window. The AI mark is a sticky flag ON THE WINDOW and is OR-ed in under the lock, never overwritten: when
    /// an AI acted while this draw was in flight, the scene just drawn lacks the mark, so the window is drawn again WITH the mark before
    /// anything is stored, and the last drawn scene always carries it.
    pub(super) fn store_drawn(
        &self,
        subject: &ActorRef,
        actor: &Actor,
        window: WindowRef,
        state: &WindowState,
        mut drawn: Drawn,
        commit: Commit,
    ) -> Result<(), EngineRefusal> {
        let shared = &self.compositor.shared;
        loop {
            let mut table = self.compositor.lock();
            let owned = table.own(subject, window)?;
            owned.marked |= drawn.marked;
            if owned.marked && !drawn.marked {
                let target = drawn.target;
                drop(table);
                drawn = self.present(window, state, actor, Some(target), true)?.0;
                continue;
            }
            // only a raise takes a new place in the stacking order
            let front = matches!(commit, Commit::Raised).then(|| table.bring_forward());
            let owned = table.own(subject, window)?;
            owned.drawn = Some(drawn);
            match &commit {
                Commit::Raised => owned.stacking = front.unwrap_or(owned.stacking),
                Commit::Moved(moved) => owned.state = moved.clone(),
                Commit::Keep => {}
            }
            if let Commit::Moved(moved) = commit {
                let event = EngineEvent::WindowMoved {
                    window,
                    state: moved,
                };
                table.publish(subject, event, &shared.limits);
            }
            return Ok(());
        }
    }
}
