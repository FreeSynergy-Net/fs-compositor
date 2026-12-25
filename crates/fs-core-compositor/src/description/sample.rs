//! The `[sample]` section as opaque typed data for the later sample maker. The reader copies it into a closed value tree and does not
//! read a single key of it; its depth is bounded.
//!
//! Pattern: Composite (a value tree) held as an opaque Value object.
//!
//! Written with AI help (Claude Sonnet 5.5).

use std::collections::BTreeMap;

use super::code::{DescriptionCode, DescriptionRefusal, refuse_at};

/// One value of the sample tree.
#[non_exhaustive]
#[derive(Clone, Debug, PartialEq)]
pub enum SampleValue {
    /// A text (a TOML date or time is kept as its text).
    Text(String),
    /// A whole number.
    Integer(i64),
    /// A fractional number.
    Float(f64),
    /// A yes or no.
    Flag(bool),
    /// A list.
    List(Vec<SampleValue>),
    /// A table.
    Table(BTreeMap<String, SampleValue>),
}

/// The `[sample]` section of a description, opaque: only the sample maker reads it.
#[derive(Clone, Debug, PartialEq)]
pub struct Sample(BTreeMap<String, SampleValue>);

impl Sample {
    /// The top-level entries, for the sample maker.
    #[must_use]
    pub fn entries(&self) -> &BTreeMap<String, SampleValue> {
        &self.0
    }

    pub(crate) fn from_table(
        table: toml::Table,
        depth_ceiling: u32,
    ) -> Result<Self, DescriptionRefusal> {
        match convert(toml::Value::Table(table), depth_ceiling, 0)? {
            SampleValue::Table(map) => Ok(Self(map)),
            _ => unreachable!("a table converts to a table"),
        }
    }
}

fn convert(
    value: toml::Value,
    ceiling: u32,
    depth: u32,
) -> Result<SampleValue, DescriptionRefusal> {
    if depth > ceiling {
        return Err(refuse_at(DescriptionCode::SampleTooDeep, "sample")
            .with_number("ceiling", ceiling.into()));
    }
    Ok(match value {
        toml::Value::String(text) => SampleValue::Text(text),
        toml::Value::Integer(number) => SampleValue::Integer(number),
        toml::Value::Float(number) => SampleValue::Float(number),
        toml::Value::Boolean(flag) => SampleValue::Flag(flag),
        toml::Value::Datetime(moment) => SampleValue::Text(moment.to_string()),
        toml::Value::Array(items) => SampleValue::List(
            items
                .into_iter()
                .map(|v| convert(v, ceiling, depth + 1))
                .collect::<Result<_, _>>()?,
        ),
        toml::Value::Table(table) => SampleValue::Table(
            table
                .into_iter()
                .map(|(k, v)| Ok((k, convert(v, ceiling, depth + 1)?)))
                .collect::<Result<_, DescriptionRefusal>>()?,
        ),
    })
}
