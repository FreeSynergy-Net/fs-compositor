//! A read connection over the object host: bound to one window and one caller, read only, bounded.
//!
//! Pattern: Adapter (the sources port on the object host). Every form is read with a NEW proof of the door for the window and the caller of
//! this connection, so the host applies sight, the AI ceiling and the visibility of records as for any client; a read that hits a bound is
//! cut and says so with the flag `partial` on its last page.
//!
//! Written with AI help (Claude Sonnet 5.5).

use std::sync::Arc;

use fs_core_compositor_sources::{
    Caller, FormData, Limits, ModuleRead, SourcesCode, SourcesRefusal, WindowId, refuse,
};
use fs_core_value::Reference;

use crate::config::ModuleSpec;
use crate::pages::{page_text, rows_fitting};
use crate::ports::{Doorway, ObjectReads, ObjectRefusal, ObjectRow, PageCursor};

/// A read connection of one window and one caller to one module.
pub struct ObjectConnection<D, R> {
    pub(crate) window: WindowId,
    pub(crate) caller: Caller,
    pub(crate) spec: ModuleSpec,
    pub(crate) limits: Limits,
    pub(crate) rows_per_page: usize,
    pub(crate) door: Arc<D>,
    pub(crate) reads: Arc<R>,
}

fn refusal_of(refusal: ObjectRefusal, module: &str, form: &Reference) -> SourcesRefusal {
    match refusal {
        ObjectRefusal::KindUnknown => {
            refuse(SourcesCode::FormUnknown).with_text("form", form.canonical())
        }
        ObjectRefusal::NotAllowed => refuse(SourcesCode::NotAdmitted).with_text("module", module),
        ObjectRefusal::Unreachable => refuse(SourcesCode::Unreachable).with_text("module", module),
    }
}

impl<D, R> ObjectConnection<D, R>
where
    D: Doorway,
    R: ObjectReads<Proof = D::Proof>,
{
    /// The pages of one form: at most `max_pages` pages of at most `max_page_bytes` each; a cut read says `partial` on its last page.
    fn read_form(&self, form: &Reference, kind: &str) -> Result<Vec<Vec<u8>>, SourcesRefusal> {
        let module = self.spec.module.as_str();
        let proof = self.door.verified(&self.window, &self.caller)?;
        let max_bytes = usize::try_from(self.limits.max_page_bytes()).unwrap_or(usize::MAX);
        let mut pages: Vec<Vec<ObjectRow>> = Vec::new();
        let mut after: Option<PageCursor> = None;
        let mut cut = true;
        for _ in 0..self.limits.max_pages() {
            let page = self
                .reads
                .list_page(kind, &proof, after.as_ref(), self.rows_per_page)
                .map_err(|refusal| refusal_of(refusal, module, form))?;
            let mut rows = page.rows;
            // a host that gives more rows than asked is cut to the asked size first (what it left over is lost: the read is partial)
            let mut shrunk = rows.len() > self.rows_per_page;
            rows.truncate(self.rows_per_page);
            let fitting = rows_fitting(&rows, max_bytes);
            shrunk |= fitting < rows.len();
            rows.truncate(fitting);
            pages.push(rows);
            if shrunk {
                break;
            }
            let Some(next) = page.next else {
                cut = false;
                break;
            };
            after = Some(next);
        }
        let last = pages.len().saturating_sub(1);
        let mut texts: Vec<Vec<u8>> = pages
            .iter()
            .enumerate()
            .map(|(index, rows)| page_text(rows, cut && index == last).into_bytes())
            .collect();
        if texts.is_empty() {
            texts.push(page_text(&[], cut).into_bytes());
        }
        Ok(texts)
    }
}

impl<D, R> ModuleRead for ObjectConnection<D, R>
where
    D: Doorway,
    R: ObjectReads<Proof = D::Proof>,
{
    fn window(&self) -> &WindowId {
        &self.window
    }

    fn caller(&self) -> &Caller {
        &self.caller
    }

    fn level(&self) -> u32 {
        self.spec.need.level()
    }

    fn read_bound(&self, forms: &[Reference]) -> Result<Vec<FormData>, SourcesRefusal> {
        let mut out = Vec::with_capacity(forms.len());
        for form in forms {
            let Some(entry) = self.spec.forms.iter().find(|entry| &entry.form == form) else {
                return Err(refuse(SourcesCode::FormUnknown).with_text("form", form.canonical()));
            };
            out.push(FormData {
                form: form.clone(),
                pages: self.read_form(form, &entry.kind)?,
            });
        }
        Ok(out)
    }

    fn beat(&self) -> Result<(), SourcesRefusal> {
        // a connection keeps no lease: every read asks the door again
        Ok(())
    }
}
