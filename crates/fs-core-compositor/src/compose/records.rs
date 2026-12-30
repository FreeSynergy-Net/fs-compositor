//! The records of a source as compose reads them from the pages of a `FormData`. Shape of a page (text, TOML): a top-level list `secret`
//! (names of fields that are secrets), an optional top-level flag `partial` (the host hid some data), an optional top-level table `label` (the text key of each field name) and a list of tables `record`; a record may have an `id` (a reference) and any number of fields
//! whose values are text, whole numbers, flags or a picture name (`{ picture = "name" }`). A secret field keeps no value at all: it is `Field::Secret` from here on, so it can only
//! ever be shown masked. Anything else in a page is refused (nothing is ignored). The object host replaces this reader later.
//!
//! Pattern: Parser at the edge (bytes in, typed records out, bounds checked once).
//!
//! Written with AI help (Claude Sonnet 5.5).

use std::collections::BTreeMap;

use fs_core_compositor_sources::FormData;
use fs_core_value::Reference;

use super::refusal::{ComposeCode, ComposeRefusal, refuse};

/// One field of a record.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Field {
    Text(String),
    Number(i64),
    Flag(bool),
    /// A secret: the value is dropped when the page is read.
    Secret,
    /// A picture NAME (no bytes); written in a page as the table `{ picture = "name" }`. A name the engine contract refuses leaves the
    /// slot unset where it is shown.
    Picture(String),
}

/// One record: its id, when it has one, and its fields.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Record {
    pub(crate) id: Option<Reference>,
    pub(crate) fields: BTreeMap<String, Field>,
}

/// The records of every form that was read, by form.
pub(crate) type FormRecords = Vec<(Reference, Vec<Record>)>;

/// The records of every form and whether any page says it is partial.
pub(crate) struct Read {
    /// The records by form.
    pub(crate) forms: FormRecords,
    /// A page carries the top-level flag `partial = true`: the host hid some data from this reader.
    pub(crate) partial: bool,
    /// The label text key of each field name, by form: the top-level table `label` of a page (`title = "people.title"`).
    pub(crate) labels: Vec<(Reference, BTreeMap<String, String>)>,
}

fn bad(form: &Reference) -> ComposeRefusal {
    refuse(ComposeCode::RecordsBad, "form", &form.canonical())
}

fn secrets(table: &toml::Table, form: &Reference) -> Result<Vec<String>, ComposeRefusal> {
    let Some(value) = table.get("secret") else {
        return Ok(Vec::new());
    };
    let toml::Value::Array(items) = value else {
        return Err(bad(form));
    };
    items
        .iter()
        .map(|item| item.as_str().map(str::to_owned).ok_or_else(|| bad(form)))
        .collect()
}

/// A picture field: a table of exactly one key `picture` holding a text.
fn picture(table: &toml::Table) -> Option<Field> {
    match (table.len(), table.get("picture")) {
        (1, Some(toml::Value::String(name))) => Some(Field::Picture(name.clone())),
        _ => None,
    }
}

fn record(
    table: &toml::Table,
    secret: &[String],
    form: &Reference,
) -> Result<Record, ComposeRefusal> {
    let mut id = None;
    let mut fields = BTreeMap::new();
    for (key, value) in table {
        if key == "id" {
            let text = value.as_str().ok_or_else(|| bad(form))?;
            id = Some(Reference::parse(text).map_err(|_| bad(form))?);
            continue;
        }
        let field = if secret.contains(key) {
            Field::Secret
        } else {
            match value {
                toml::Value::String(text) => Field::Text(text.clone()),
                toml::Value::Integer(number) => Field::Number(*number),
                toml::Value::Boolean(flag) => Field::Flag(*flag),
                toml::Value::Table(table) => picture(table).ok_or_else(|| bad(form))?,
                _ => return Err(bad(form)),
            }
        };
        fields.insert(key.clone(), field);
    }
    Ok(Record { id, fields })
}

/// Reads every page of every form; at most `limit` records per form.
pub(crate) fn read_records(forms: &[FormData], limit: usize) -> Result<Read, ComposeRefusal> {
    let mut all = Vec::new();
    let mut partial = false;
    let mut labels = Vec::new();
    for data in forms {
        let mut records = Vec::new();
        let mut form_labels = BTreeMap::new();
        for page in &data.pages {
            let text = std::str::from_utf8(page).map_err(|_| bad(&data.form))?;
            let table: toml::Table = text.parse().map_err(|_| bad(&data.form))?;
            let secret = secrets(&table, &data.form)?;
            match table.get("label") {
                None => {}
                Some(toml::Value::Table(pairs)) => {
                    for (field, key) in pairs {
                        let key = key.as_str().ok_or_else(|| bad(&data.form))?;
                        form_labels.insert(field.clone(), key.to_owned());
                    }
                }
                Some(_) => return Err(bad(&data.form)),
            }
            match table.get("partial") {
                None => {}
                Some(toml::Value::Boolean(flag)) => partial |= *flag,
                Some(_) => return Err(bad(&data.form)),
            }
            let rows = match table.get("record") {
                None => &[][..],
                Some(toml::Value::Array(rows)) => rows.as_slice(),
                Some(_) => return Err(bad(&data.form)),
            };
            for row in rows {
                let toml::Value::Table(row) = row else {
                    return Err(bad(&data.form));
                };
                records.push(record(row, &secret, &data.form)?);
                if records.len() > limit {
                    return Err(bad(&data.form));
                }
            }
        }
        labels.push((data.form.clone(), form_labels));
        all.push((data.form.clone(), records));
    }
    Ok(Read {
        forms: all,
        partial,
        labels,
    })
}
