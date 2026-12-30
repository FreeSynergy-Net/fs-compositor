//! A fake [`ModuleLink`] and [`ModuleRead`]: told per window which modules are admitted and what a module answers. Its binding to the window is checked by the port entry `read_forms`, not by this fake; it follows the rule
//! of the binding rule (a connection reads only for the window it was made for) and is the reference for the rows the real link must also pass.
//!
//! Pattern: Fake (a scripted answer behind a port).

use std::collections::HashMap;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Arc, Mutex};

use fs_core_compositor_sources::{
    Admitted, Caller, FormData, Limits, ModuleLink, ModuleName, ModuleRead, SourcesCode,
    SourcesRefusal, WindowId, refuse,
};
use fs_core_value::Reference;

/// What the fake link knows about one module: its answer for every form and the level it negotiates.
#[derive(Clone, Debug)]
struct Script {
    level: u32,
    forms: Vec<FormData>,
}

/// A [`ModuleLink`] that admits what a test tells it to, per window.
#[derive(Debug, Default)]
pub struct FakeModuleLink {
    admitted: Mutex<HashMap<WindowId, Vec<Admitted>>>,
    scripts: Mutex<HashMap<ModuleName, Script>>,
    everywhere: Mutex<Vec<Admitted>>,
    per_caller: Mutex<Vec<(Caller, Admitted)>>,
    callers: Mutex<Vec<Caller>>,
    connects: Mutex<Vec<WindowId>>,
    unreachable: Mutex<Vec<ModuleName>>,
    beats: Arc<AtomicU32>,
}

impl FakeModuleLink {
    /// A link that admits nothing.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Admits `admitted` for `window` and lets the module answer `forms` at `level`.
    ///
    /// # Panics
    /// When a lock was poisoned by a panicking test.
    pub fn admit(&self, window: WindowId, admitted: Admitted, level: u32, forms: Vec<FormData>) {
        self.scripts
            .lock()
            .expect("scripts")
            .insert(admitted.module.clone(), Script { level, forms });
        self.admitted
            .lock()
            .expect("admitted")
            .entry(window)
            .or_default()
            .push(admitted);
    }

    /// Admits `admitted` for EVERY window (the ids of windows are not known before they open) and lets the module answer `forms` at `level`.
    ///
    /// # Panics
    /// When a lock was poisoned by a panicking test.
    pub fn admit_everywhere(&self, admitted: Admitted, level: u32, forms: Vec<FormData>) {
        self.scripts
            .lock()
            .expect("scripts")
            .insert(admitted.module.clone(), Script { level, forms });
        self.everywhere.lock().expect("everywhere").push(admitted);
    }

    /// Admits `admitted` for EVERY window but only for `caller` (the subject and actor of one word), and lets the module answer `forms` at
    /// `level`. A module admitted this way is neither listed nor connectable for any other caller.
    ///
    /// # Panics
    /// When a lock was poisoned by a panicking test.
    pub fn admit_for_caller(
        &self,
        caller: Caller,
        admitted: Admitted,
        level: u32,
        forms: Vec<FormData>,
    ) {
        self.scripts
            .lock()
            .expect("scripts")
            .insert(admitted.module.clone(), Script { level, forms });
        self.per_caller
            .lock()
            .expect("per_caller")
            .push((caller, admitted));
    }

    /// The callers of every `connect` so far, in order.
    ///
    /// # Panics
    /// When a lock was poisoned by a panicking test.
    #[must_use]
    pub fn callers(&self) -> Vec<Caller> {
        self.callers.lock().expect("callers").clone()
    }

    /// Makes `module` unreachable: `connect` refuses with `unreachable`.
    ///
    /// # Panics
    /// When a lock was poisoned by a panicking test.
    pub fn make_unreachable(&self, module: ModuleName) {
        self.unreachable.lock().expect("unreachable").push(module);
    }

    /// The windows `connect` was asked for, in order (a window whose id never reaches the link never shows up here).
    ///
    /// # Panics
    /// When a lock was poisoned by a panicking test.
    #[must_use]
    pub fn connects(&self) -> Vec<WindowId> {
        self.connects.lock().expect("connects").clone()
    }

    /// How many beats all connections of this link have kept.
    #[must_use]
    pub fn beats(&self) -> u32 {
        self.beats.load(Ordering::SeqCst)
    }
}

impl ModuleLink for FakeModuleLink {
    fn admitted(&self, window: &WindowId, caller: &Caller) -> Vec<Admitted> {
        let mut all = self
            .admitted
            .lock()
            .expect("admitted")
            .get(window)
            .cloned()
            .unwrap_or_default();
        all.extend(self.everywhere.lock().expect("everywhere").iter().cloned());
        all.extend(
            self.per_caller
                .lock()
                .expect("per_caller")
                .iter()
                .filter(|(who, _)| who == caller)
                .map(|(_, admitted)| admitted.clone()),
        );
        all
    }

    fn connect(
        &self,
        window: &WindowId,
        caller: &Caller,
        module: &ModuleName,
        _limits: &Limits,
    ) -> Result<Box<dyn ModuleRead>, SourcesRefusal> {
        self.connects.lock().expect("connects").push(*window);
        self.callers.lock().expect("callers").push(caller.clone());
        let named = |code| refuse(code).with_text("module", module.as_str());
        if !self
            .admitted(window, caller)
            .iter()
            .any(|a| &a.module == module)
        {
            return Err(named(SourcesCode::NotAdmitted));
        }
        if self
            .unreachable
            .lock()
            .expect("unreachable")
            .contains(module)
        {
            return Err(named(SourcesCode::Unreachable));
        }
        let script = self
            .scripts
            .lock()
            .expect("scripts")
            .get(module)
            .cloned()
            .ok_or_else(|| named(SourcesCode::Unreachable))?;
        Ok(Box::new(FakeModuleRead {
            window: *window,
            caller: caller.clone(),
            script,
            beats: Arc::clone(&self.beats),
        }))
    }
}

/// A [`ModuleRead`] bound to the window it was made for; the port entry `read_forms` refuses a read that names another window.
#[derive(Debug)]
pub struct FakeModuleRead {
    window: WindowId,
    caller: Caller,
    script: Script,
    beats: Arc<AtomicU32>,
}

impl ModuleRead for FakeModuleRead {
    fn window(&self) -> &WindowId {
        &self.window
    }

    fn caller(&self) -> &Caller {
        &self.caller
    }

    fn level(&self) -> u32 {
        self.script.level
    }

    fn read_bound(&self, forms: &[Reference]) -> Result<Vec<FormData>, SourcesRefusal> {
        forms
            .iter()
            .map(|form| {
                self.script
                    .forms
                    .iter()
                    .find(|data| &data.form == form)
                    .cloned()
                    .ok_or_else(|| refuse(SourcesCode::FormUnknown))
            })
            .collect()
    }

    fn beat(&self) -> Result<(), SourcesRefusal> {
        self.beats.fetch_add(1, Ordering::SeqCst);
        Ok(())
    }
}

/// A [`ModuleLink`] that several holders share: the compositor owns one handle, the test keeps another to script the module.
#[derive(Clone, Debug, Default)]
pub struct SharedLink(pub Arc<FakeModuleLink>);

impl ModuleLink for SharedLink {
    fn admitted(&self, window: &WindowId, caller: &Caller) -> Vec<Admitted> {
        self.0.admitted(window, caller)
    }

    fn connect(
        &self,
        window: &WindowId,
        caller: &Caller,
        module: &ModuleName,
        limits: &Limits,
    ) -> Result<Box<dyn ModuleRead>, SourcesRefusal> {
        self.0.connect(window, caller, module, limits)
    }
}
