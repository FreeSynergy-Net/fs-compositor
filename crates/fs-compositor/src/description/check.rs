//! The checks across the whole description that the reader can make without a catalog: every node id is unique, every source number
//! names a source, every action names a place. (The bind part checks the rest against the catalog.)
//!
//! Pattern: Visitor (one walk over the tree, collecting ids and references).
//!
//! Written with AI help (Claude Sonnet 5.5).

use std::collections::BTreeSet;

use super::code::{DescriptionCode, DescriptionRefusal, refuse_at};
use super::model::{Description, MenuLine, Place, PlaceContent};
use super::names::ElementId;

type Found<T> = Result<T, DescriptionRefusal>;

#[derive(Default)]
struct Walk {
    seen: BTreeSet<ElementId>,
    places: BTreeSet<ElementId>,
    source_uses: Vec<(String, u32)>,
}

impl Walk {
    fn id(&mut self, element: &ElementId) -> Found<()> {
        if self.seen.insert(element.clone()) {
            Ok(())
        } else {
            Err(refuse_at(DescriptionCode::ElementTwice, "").with_text("element", element.as_str()))
        }
    }

    fn menu(&mut self, lines: &[MenuLine]) -> Found<()> {
        for line in lines {
            self.id(&line.element)?;
            if let Some((number, _)) = &line.command {
                self.source_uses
                    .push((line.element.as_str().to_owned(), *number));
            }
            self.menu(&line.children)?;
        }
        Ok(())
    }

    fn places(&mut self, places: &[Place]) -> Found<()> {
        for place in places {
            self.id(&place.element)?;
            self.places.insert(place.element.clone());
            match &place.content {
                PlaceContent::Block(block) => {
                    self.source_uses
                        .extend(block.source.map(|n| (place.element.as_str().to_owned(), n)));
                    for bind in &block.binds {
                        self.id(&bind.element)?;
                        self.source_uses
                            .extend(bind.source.map(|n| (bind.element.as_str().to_owned(), n)));
                    }
                }
                PlaceContent::Frame(frame) => self.places(&frame.children)?,
            }
        }
        Ok(())
    }
}

/// Runs the checks over a read description.
///
/// # Errors
/// `element-twice`, `source-number-bad` or `action-target-unknown`.
pub(crate) fn check_references(description: &Description) -> Found<()> {
    let mut walk = Walk::default();
    for element in description
        .requires
        .iter()
        .map(|r| &r.element)
        .chain(description.sources.iter().map(|s| &s.element))
        .chain(description.pages.iter().map(|p| &p.element))
        .chain(description.actions.iter().map(|a| &a.element))
        .chain(description.views.iter().map(|v| &v.element))
        .chain(
            description
                .views
                .iter()
                .flat_map(|v| v.orders.iter().map(|o| &o.element)),
        )
        .chain(description.messages.iter().map(|m| &m.element))
    {
        walk.id(element)?;
    }
    walk.menu(&description.menu)?;
    for page in &description.pages {
        walk.places(&page.places)?;
    }
    walk.source_uses.extend(
        description
            .actions
            .iter()
            .map(|a| (a.element.as_str().to_owned(), a.source)),
    );
    let count = u32::try_from(description.sources.len()).unwrap_or(u32::MAX);
    for (at, number) in &walk.source_uses {
        if *number == 0 || *number > count {
            return Err(refuse_at(DescriptionCode::SourceNumberBad, at)
                .with_number("source", (*number).into())
                .with_number("count", count.into()));
        }
    }
    for action in &description.actions {
        if let Some(target) = &action.at
            && !walk.places.contains(target)
        {
            return Err(refuse_at(
                DescriptionCode::ActionTargetUnknown,
                action.element.as_str(),
            )
            .with_text("element", target.as_str()));
        }
    }
    Ok(())
}
