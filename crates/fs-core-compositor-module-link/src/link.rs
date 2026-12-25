//! The link itself: the port of the display on the module host.
//!
//! Pattern: Adapter + Facade. The module host takes `&self` and holds one lock per module name, so windows that connect to different
//! modules never wait for each other and two callers of one module cause one start; the list of the installed modules and the stamps are
//! never kept here.
//!
//! Written with AI help (Claude Sonnet 5.5).

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError, Weak};

use fs_core_compositor_sources::{
    Actor, Admitted, Caller, Limits, ModuleLink, ModuleName, ModuleRead, SourcesCode,
    SourcesRefusal, WindowId, refuse,
};
use fs_core_module::installed::{Installed, OpenRefused};
use fs_core_module::run::{Levels, ModuleHost, Starter};
use fs_core_value::{CheckedName as _, ModuleName as HostName};

use crate::connection::{Bound, Handle, Parts};
use crate::mapping::from_ensure;
use crate::mint::HelloMint;
use crate::ports::{Admission, Clock, Minter, WindowOwner};

/// How the module host is made: the start of a service, the runtime folder of the person (absolute) and the bounds and levels of the host.
pub struct HostSettings {
    /// Starts the service of a module (`ProcessStarter` in production).
    pub starter: Box<dyn Starter>,
    /// The runtime folder of this person; the sockets live in a private folder of it.
    pub runtime_dir: PathBuf,
    /// How long and how often the host waits.
    pub limits: fs_core_module::run::Limits,
    /// The levels of the module contract the host works with.
    pub levels: Levels,
}

/// The four ports of the border.
#[derive(Clone)]
pub struct LinkPorts {
    /// The door's decision per subject, actor and module.
    pub admission: Arc<dyn Admission>,
    /// Whose window it is.
    pub owners: Arc<dyn WindowOwner>,
    /// The stamp of a call.
    pub minter: Arc<dyn Minter>,
    /// The clock of the idle drop.
    pub clock: Arc<dyn Clock>,
}

/// What keys a connection: one window, one actor of a word, one module. The starter and an AI on the same window have different
/// connections, each with its own admission and its own stamps.
type Key = (WindowId, Actor, ModuleName);

/// The sources port implemented on the module host.
pub struct ModuleHostLink {
    host: ModuleHost,
    ports: LinkPorts,
    held: Mutex<HashMap<Key, Weak<Bound>>>,
}

impl ModuleHostLink {
    /// A link over the install folder `root` (a dev folder: `<root>/<module>/module.toml`, `forms.toml`, `service`).
    ///
    /// # Errors
    /// The refusal of the module host when the folder is not trusted (not user-owned, writable by others, a link, ...); nothing is listed then.
    pub fn open(
        root: &Path,
        now_ms: u64,
        settings: HostSettings,
        ports: LinkPorts,
    ) -> Result<Self, OpenRefused> {
        let installed = Installed::open(root, now_ms)?;
        let host = ModuleHost::new(
            installed,
            settings.starter,
            &settings.runtime_dir,
            settings.limits,
            settings.levels,
        );
        Ok(Self::over(host, ports))
    }

    /// A link over a module host that is made already.
    #[must_use]
    pub fn over(host: ModuleHost, ports: LinkPorts) -> Self {
        Self {
            host,
            ports,
            held: Mutex::new(HashMap::new()),
        }
    }

    /// Reads the install folder again (a short write lock of the installed list of the host).
    ///
    /// # Errors
    /// The cause the module host gives for the install folder.
    pub fn refresh(&self, now_ms: u64) -> Result<usize, fs_core_module::installed::Cause> {
        self.host.refresh_installed(now_ms)
    }

    fn held(&self) -> MutexGuard<'_, HashMap<Key, Weak<Bound>>> {
        self.held.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Drops every connection that was idle longer than its `idle_drop` and forgets the ones that are gone; how many were dropped now.
    ///
    /// Only the connection is released (a later read answers `connection-closed`). The service of the module keeps running: other windows
    /// may use it, and ending a service nobody uses is a card of the module host.
    pub fn sweep(&self) -> usize {
        let mut held = self.held();
        let mut dropped = 0;
        held.retain(|_, weak| {
            let Some(bound) = weak.upgrade() else {
                return false;
            };
            let was_open = bound.is_open();
            let gone = bound.drop_if_idle();
            if was_open && gone {
                dropped += 1;
            }
            !gone
        });
        dropped
    }

    /// How many connections are held now (dropped and finished ones are not counted).
    #[must_use]
    pub fn connections(&self) -> usize {
        self.held()
            .values()
            .filter_map(Weak::upgrade)
            .filter(|bound| bound.is_open())
            .count()
    }

    /// Whether `window` belongs to the subject of `caller` (a caller cannot name the window of another subject).
    fn owns(&self, window: &WindowId, caller: &Caller) -> bool {
        self.ports.owners.subject_of(window).as_ref() == Some(&caller.subject)
    }

    fn not_admitted(module: &ModuleName) -> SourcesRefusal {
        refuse(SourcesCode::NotAdmitted).with_text("module", module.as_str())
    }
}

impl ModuleLink for ModuleHostLink {
    fn admitted(&self, window: &WindowId, caller: &Caller) -> Vec<Admitted> {
        if !self.owns(window, caller) {
            return Vec::new();
        }
        let (subject, actor) = (&caller.subject, &caller.actor);
        self.host
            .installed()
            .list()
            .filter_map(|installed| ModuleName::parse(installed.name.as_str()).ok())
            .filter_map(|module| {
                self.ports
                    .admission
                    .may_connect(subject, actor, &module)
                    .ok()
                    .map(|need| Admitted { module, need })
            })
            .collect()
    }

    fn connect(
        &self,
        window: &WindowId,
        caller: &Caller,
        module: &ModuleName,
        limits: &Limits,
    ) -> Result<Box<dyn ModuleRead>, SourcesRefusal> {
        if !self.owns(window, caller) {
            return Err(Self::not_admitted(module));
        }
        // the door is asked on EVERY connect, also when a connection of this caller is held already
        let need = self
            .ports
            .admission
            .may_connect(&caller.subject, &caller.actor, module)
            .map_err(|_| Self::not_admitted(module))?;
        let key = (*window, caller.actor.clone(), module.clone());
        if let Some(held) = self.held().get(&key).and_then(Weak::upgrade)
            && held.is_open()
            && held.level() >= need.level()
        {
            return Ok(Box::new(Handle(held)));
        }
        let name = HostName::parse(module.as_str()).map_err(|_| Self::not_admitted(module))?;
        let mint = HelloMint {
            minter: self.ports.minter.as_ref(),
            caller,
            module,
        };
        let connected = self
            .host
            .ensure_running(&name, &mint)
            .map_err(|error| from_ensure(error, module))?;
        let forms =
            self.host.installed().declared_forms(&name).map_err(|_| {
                refuse(SourcesCode::Unreachable).with_text("module", module.as_str())
            })?;
        if connected.level < need.level() {
            return Err(refuse(SourcesCode::VersionTooOld)
                .with_text("module", module.as_str())
                .with_number("wanted", u64::from(need.level()))
                .with_number("offered", u64::from(connected.level)));
        }
        let bound = Arc::new(Bound::new(Parts {
            window: *window,
            module: module.clone(),
            level: connected.level,
            client: connected.client,
            forms,
            limits: *limits,
            caller: caller.clone(),
            minter: Arc::clone(&self.ports.minter),
            clock: Arc::clone(&self.ports.clock),
        }));
        let mut held = self.held();
        held.retain(|_, weak| weak.upgrade().is_some_and(|other| other.is_open()));
        held.insert(key, Arc::downgrade(&bound));
        Ok(Box::new(Handle(bound)))
    }
}
