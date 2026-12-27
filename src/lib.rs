//! Strict, borrowed metadata for local catalogs. No I/O.
//!
//! ```
//! let p = exitd_providers::parse("schema=1\nid=demo\nname=Demo\ntags=sample")?;
//! assert_eq!(p.id(), "demo");
//! # Ok::<(),exitd_providers::Error>(())
//! ```
#![forbid(unsafe_code)]
use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

pub const MAX_BYTES: usize = 4096;
#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub enum Kind {
    TooLarge,
    Syntax,
    UnknownField,
    DuplicateField,
    Missing(&'static str),
    UnsupportedSchema,
    InvalidId,
    InvalidName,
    InvalidTag,
    DuplicateTag,
    TooManyTags,
}
#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub struct Error {
    /// One-based; None for document-level errors.
    pub line: Option<usize>,
    pub kind: Kind,
}
impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if let Some(n) = self.line {
            write!(f, "line {n}: ")?;
        }
        write!(f, "{:?}", self.kind)
    }
}
impl std::error::Error for Error {}
#[derive(Debug, PartialEq, Eq)]
pub struct Provider<'a> {
    id: &'a str,
    name: &'a str,
    tags: BTreeSet<&'a str>,
}
impl<'a> Provider<'a> {
    pub fn id(&self) -> &'a str {
        self.id
    }
    pub fn name(&self) -> &'a str {
        self.name
    }
    /// Unique tags in ascending ASCII order.
    pub fn tags(&self) -> impl Iterator<Item = &'a str> + '_ {
        self.tags.iter().copied()
    }
}

/// Parse one v1 document, borrowing its field values.
pub fn parse(text: &str) -> Result<Provider<'_>, Error> {
    if text.len() > MAX_BYTES {
        return Err(Error {
            line: None,
            kind: Kind::TooLarge,
        });
    }
    let mut fields = BTreeMap::new();
    for (i, line) in text.lines().enumerate() {
        let (key, value) = line.split_once('=').ok_or(Error {
            line: Some(i + 1),
            kind: Kind::Syntax,
        })?;
        if !matches!(key, "schema" | "id" | "name" | "tags") {
            return Err(Error {
                line: Some(i + 1),
                kind: Kind::UnknownField,
            });
        }
        if fields.insert(key, (i + 1, value)).is_some() {
            return Err(Error {
                line: Some(i + 1),
                kind: Kind::DuplicateField,
            });
        }
    }
    let get = |key: &'static str| {
        fields.get(key).copied().ok_or(Error {
            line: None,
            kind: Kind::Missing(key),
        })
    };
    let (n, schema) = get("schema")?;
    if schema != "1" {
        return Err(Error {
            line: Some(n),
            kind: Kind::UnsupportedSchema,
        });
    }
    let (n, id) = get("id")?;
    if !slug(id) {
        return Err(Error {
            line: Some(n),
            kind: Kind::InvalidId,
        });
    }
    let (n, name) = get("name")?;
    if name.is_empty()
        || name.trim() != name
        || name.chars().count() > 80
        || name.chars().any(char::is_control)
    {
        return Err(Error {
            line: Some(n),
            kind: Kind::InvalidName,
        });
    }
    let (n, raw) = get("tags")?;
    let error = |kind| Error {
        line: Some(n),
        kind,
    };
    let mut tags = BTreeSet::new();
    for tag in raw.split(',') {
        if !slug(tag) {
            return Err(error(Kind::InvalidTag));
        }
        if !tags.insert(tag) {
            return Err(error(Kind::DuplicateTag));
        }
        if tags.len() > 16 {
            return Err(error(Kind::TooManyTags));
        }
    }
    Ok(Provider { id, name, tags })
}
fn slug(s: &str) -> bool {
    s.len() <= 32
        && s.as_bytes().first().is_some_and(u8::is_ascii_lowercase)
        && !s.ends_with('-')
        && !s.contains("--")
        && s.bytes()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == b'-')
}
