//! The link: which modules a window may read (the door says who may), and a read connection to one of them.
//!
//! Pattern: Adapter (the sources port on the object host); two small ports (`Doorway`, `ObjectReads`) hold everything foreign.
//!
//! Written with AI help (Claude Sonnet 5.5).

use std::sync::Arc;

use fs_compositor_sources::{
    Admitted, Caller, Limits, ModuleLink, ModuleName, ModuleRead, SourcesCode, SourcesRefusal,
    WindowId, refuse,
};

use crate::config::ObjectLinkConfig;
use crate::connection::ObjectConnection;
use crate::ports::{Doorway, ObjectReads};

/// The link over the object host.
pub struct ObjectLink<D, R> {
    door: Arc<D>,
    reads: Arc<R>,
    config: ObjectLinkConfig,
}

impl<D, R> ObjectLink<D, R> {
    /// A link over `door` and `reads` with the modules of `config`.
    ///
    /// # Errors
    /// `limits-bad` when `rows_per_page` is 0.
    pub fn new(
        door: Arc<D>,
        reads: Arc<R>,
        config: ObjectLinkConfig,
    ) -> Result<Self, SourcesRefusal> {
        if config.rows_per_page == 0 {
            return Err(refuse(SourcesCode::LimitsBad).with_text("field", "rows-per-page"));
        }
        Ok(Self {
            door,
            reads,
            config,
        })
    }
}

impl<D, R> ModuleLink for ObjectLink<D, R>
where
    D: Doorway + 'static,
    R: ObjectReads<Proof = D::Proof> + 'static,
{
    fn admitted(&self, window: &WindowId, caller: &Caller) -> Vec<Admitted> {
        if self.door.verified(window, caller).is_err() {
            return Vec::new();
        }
        self.config
            .modules
            .iter()
            .map(|spec| Admitted {
                module: spec.module.clone(),
                need: spec.need,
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
        let Some(spec) = self
            .config
            .modules
            .iter()
            .find(|spec| &spec.module == module)
        else {
            return Err(refuse(SourcesCode::NotAdmitted).with_text("module", module.as_str()));
        };
        // the door is asked now: a caller it does not verify gets no connection
        let _proof = self.door.verified(window, caller)?;
        Ok(Box::new(ObjectConnection {
            window: *window,
            caller: caller.clone(),
            spec: spec.clone(),
            limits: *limits,
            rows_per_page: self.config.rows_per_page,
            door: Arc::clone(&self.door),
            reads: Arc::clone(&self.reads),
        }))
    }
}
