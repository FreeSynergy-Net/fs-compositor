//! One read connection of one window to one module.
//!
//! Pattern: Proxy (a [`ModuleRead`] over the connector client) with a lease: the connection is kept while the window beats and is
//! dropped after `Limits::idle_drop` without a beat or a read. It has no word that writes: only `page` is ever sent.
//!
//! Written with AI help (Claude Sonnet 5.5).

use std::os::unix::net::UnixStream;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use fs_core_compositor_sources::{
    Caller, FormData, Limits, ModuleName, ModuleRead, SourcesCode, SourcesRefusal, WindowId, refuse,
};
use fs_core_connector::{CallError, Client};
use fs_core_module::installed::DeclaredForm;
use fs_core_value::Reference;

use crate::pages;
use crate::ports::{Clock, MintRequest, Minter};

/// The prefix of the reference of a declared form: `urn:fs:form:<name>`.
const FORM_PREFIX: &str = "urn:fs:form:";

/// What a connection is made of.
pub(crate) struct Parts {
    pub(crate) window: WindowId,
    pub(crate) module: ModuleName,
    pub(crate) level: u32,
    pub(crate) client: Client<UnixStream>,
    pub(crate) forms: Vec<DeclaredForm>,
    pub(crate) limits: Limits,
    pub(crate) caller: Caller,
    pub(crate) minter: Arc<dyn Minter>,
    pub(crate) clock: Arc<dyn Clock>,
}

struct Lease {
    client: Option<Client<UnixStream>>,
    last: Duration,
}

/// The state of one connection, shared between the handle of the feed and the link (which drops idle connections).
pub(crate) struct Bound {
    window: WindowId,
    module: ModuleName,
    level: u32,
    forms: Vec<DeclaredForm>,
    limits: Limits,
    caller: Caller,
    minter: Arc<dyn Minter>,
    clock: Arc<dyn Clock>,
    lease: Mutex<Lease>,
}

impl Bound {
    pub(crate) fn new(parts: Parts) -> Self {
        let last = parts.clock.now();
        Self {
            window: parts.window,
            module: parts.module,
            level: parts.level,
            forms: parts.forms,
            limits: parts.limits,
            caller: parts.caller,
            minter: parts.minter,
            lease: Mutex::new(Lease {
                client: Some(parts.client),
                last,
            }),
            clock: parts.clock,
        }
    }

    fn lock(&self) -> MutexGuard<'_, Lease> {
        self.lease.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn closed(&self) -> SourcesRefusal {
        refuse(SourcesCode::ConnectionClosed).with_text("module", self.module.as_str())
    }

    fn expired(&self, lease: &Lease) -> bool {
        self.clock.now().saturating_sub(lease.last) > self.limits.idle_drop()
    }

    /// Drops the connection when it was idle longer than `idle_drop`; whether it is dropped (now or before).
    pub(crate) fn drop_if_idle(&self) -> bool {
        let mut lease = self.lock();
        if lease.client.is_some() && self.expired(&lease) {
            lease.client = None;
        }
        lease.client.is_none()
    }

    /// The level the module said.
    pub(crate) fn level(&self) -> u32 {
        self.level
    }

    /// Whether the connection is still held.
    pub(crate) fn is_open(&self) -> bool {
        self.lock().client.is_some()
    }

    /// The name of the declared form `form` is the reference of, as `name@version`.
    fn declared(&self, form: &Reference) -> Option<String> {
        let canonical = form.canonical();
        let name = canonical.strip_prefix(FORM_PREFIX)?;
        let found = self.forms.iter().find(|declared| declared.name == name)?;
        Some(format!("{}@{}", found.name, found.version))
    }

    fn unknown(form: &Reference) -> SourcesRefusal {
        refuse(SourcesCode::FormUnknown).with_text("form", form.canonical())
    }

    /// One call with a fresh stamp. A broken line drops the connection; a refusal of the module is `not-admitted`.
    fn call(&self, lease: &mut Lease, body: Vec<u8>) -> Result<Vec<u8>, SourcesRefusal> {
        let client = lease.client.as_mut().ok_or_else(|| self.closed())?;
        let request = MintRequest {
            subject: self.caller.subject.clone(),
            actor: self.caller.actor.clone(),
            audience: self.module.clone(),
            connection: *client.connection().as_bytes(),
        };
        let module = self.module.as_str();
        let stamp = self
            .minter
            .mint(&request)
            .map_err(|_| refuse(SourcesCode::NotAdmitted).with_text("module", module))?;
        match client.call(Some(stamp), body) {
            Ok(answer) => Ok(answer),
            Err(CallError::Refused) => {
                Err(refuse(SourcesCode::NotAdmitted).with_text("module", module))
            }
            Err(_) => {
                lease.client = None;
                Err(self.closed())
            }
        }
    }

    fn failed(&self, form: &str, what: &str) -> SourcesRefusal {
        refuse(SourcesCode::Unreachable)
            .with_text("module", self.module.as_str())
            .with_text("form", form)
            .with_text("reason", what)
    }

    fn read_form(
        &self,
        lease: &mut Lease,
        reference: &Reference,
        name: &str,
    ) -> Result<FormData, SourcesRefusal> {
        let max_bytes = usize::try_from(self.limits.max_page_bytes()).unwrap_or(usize::MAX);
        let max_pages = usize::try_from(self.limits.max_pages()).unwrap_or(usize::MAX);
        let mut cursor = Vec::new();
        let mut collected: Vec<Vec<u8>> = Vec::new();
        loop {
            let body = self.call(lease, pages::call(name, &cursor))?;
            let Ok(page) = pages::read(&body) else {
                lease.client = None;
                return Err(self.failed(name, "bad-answer"));
            };
            if page.message.len() > max_bytes {
                return Err(self.failed(name, "page-too-large"));
            }
            collected.push(page.message);
            if page.next.is_empty() {
                break;
            }
            if collected.len() >= max_pages {
                return Err(self.failed(name, "too-many-pages"));
            }
            cursor = page.next;
        }
        Ok(FormData {
            form: reference.clone(),
            pages: collected,
        })
    }
}

/// The handle a feed holds: [`ModuleRead`] over the shared state of the connection.
pub(crate) struct Handle(pub(crate) Arc<Bound>);

impl ModuleRead for Handle {
    fn window(&self) -> &WindowId {
        &self.0.window
    }

    fn caller(&self) -> &Caller {
        &self.0.caller
    }

    fn level(&self) -> u32 {
        self.0.level
    }

    fn read_bound(&self, forms: &[Reference]) -> Result<Vec<FormData>, SourcesRefusal> {
        let bound = &self.0;
        let mut lease = bound.lock();
        if lease.client.is_some() && bound.expired(&lease) {
            lease.client = None;
        }
        if lease.client.is_none() {
            return Err(bound.closed());
        }
        // every form is checked before the first call: a read that names an undeclared form asks nothing
        let mut names = Vec::with_capacity(forms.len());
        for form in forms {
            names.push(bound.declared(form).ok_or_else(|| Bound::unknown(form))?);
        }
        let mut answered = Vec::with_capacity(forms.len());
        for (form, name) in forms.iter().zip(&names) {
            answered.push(bound.read_form(&mut lease, form, name)?);
        }
        lease.last = bound.clock.now();
        Ok(answered)
    }

    /// There is no heartbeat word in the module contract (eight words, none of them a ping): the beat renews the lease of the connection
    /// on the clock of this crate and sends nothing. A connection past its idle time is already dropped.
    fn beat(&self) -> Result<(), SourcesRefusal> {
        let bound = &self.0;
        let mut lease = bound.lock();
        if lease.client.is_some() && bound.expired(&lease) {
            lease.client = None;
        }
        if lease.client.is_none() {
            return Err(bound.closed());
        }
        lease.last = bound.clock.now();
        Ok(())
    }
}
