//! What the Tool saves: `main`'s `SqlInput`, `{ source, dialect, indent }`.

use serde::{Deserialize, Serialize};
use ui::shells::transformer::{Picks, Stored};

use super::DEFAULT_INDENT;

/// `main`'s `SqlFormatDialect`, in the order its select lists them.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
pub(super) enum Dialect {
    #[default]
    Sql,
    Postgresql,
    Mysql,
    Sqlite,
    Bigquery,
}

impl Dialect {
    const ALL: [Self; 5] = [
        Self::Sql,
        Self::Postgresql,
        Self::Mysql,
        Self::Sqlite,
        Self::Bigquery,
    ];

    pub(super) fn key(self) -> &'static str {
        match self {
            Self::Sql => "sql",
            Self::Postgresql => "postgresql",
            Self::Mysql => "mysql",
            Self::Sqlite => "sqlite",
            Self::Bigquery => "bigquery",
        }
    }

    pub(super) fn from_key(key: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|dialect| dialect.key() == key)
    }
}

/// A dialect that is none of the five, or an indent that is no number, takes
/// the default when saved fields are read (strict by type, ADR-0032 §4).
#[derive(Deserialize, Serialize)]
pub(super) struct Fields {
    pub(super) source: String,
    pub(super) dialect: Dialect,
    pub(super) indent: u8,
}

/// `main`'s `INITIAL`: the standard dialect and two spaces.
impl Default for Fields {
    fn default() -> Self {
        Self {
            source: String::new(),
            dialect: Dialect::default(),
            indent: DEFAULT_INDENT,
        }
    }
}

impl Stored for Fields {
    fn restored(self) -> (String, Option<String>) {
        let indent = self.indent.to_string();
        (
            self.source,
            Some(Picks::encode(&[self.dialect.key(), &indent])),
        )
    }

    fn of(source: &str, chosen: &str) -> Self {
        let picks = Picks::of(chosen);
        Self {
            source: source.to_owned(),
            dialect: Dialect::from_key(picks.value(0)).unwrap_or_default(),
            indent: picks.value(1).parse().unwrap_or(DEFAULT_INDENT),
        }
    }
}
