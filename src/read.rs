//! How a data file that other repositories read is read: a field this reader does not know
//! is passed over with a notice, so that an added field holds nobody up. Not so for one
//! about zones, prices or rights, which is refused, and the repository that owns the files
//! refuses every unknown field. A `schema` number raised over [`SCHEMA`] says that a field
//! changed its meaning; such a file is refused.

use std::io::Write as _;
use std::path::Path;

use serde::de::{DeserializeOwned, Error as _};

/// The highest file schema this reader knows; a file that names none is of schema 1.
pub const SCHEMA: u32 = 1;

/// A field whose name holds one of these is about zones, prices or rights.
const BINDING: [&str; 10] = [
    "zone", "price", "cost", "allow", "deny", "enable", "only", "right", "forbid", "exclude",
];

/// A parsed data file and where it holds fields this reader does not know.
#[derive(Debug)]
pub struct Parsed<T> {
    value: T,
    /// Per unknown field the table it stands in: known names and indexes only. The field's
    /// own name is the file's text and is not kept.
    unknown_in: Vec<String>,
    binding: bool,
}

/// Parse a data file. A newer schema is an error; unknown fields are noted for
/// [`Parsed::accept`].
pub fn parse<T: DeserializeOwned>(text: &str) -> Result<Parsed<T>, toml::de::Error> {
    #[derive(serde::Deserialize)]
    struct Head {
        schema: Option<u32>,
    }
    if let Some(schema) = toml::from_str::<Head>(text)?.schema
        && schema > SCHEMA
    {
        return Err(toml::de::Error::custom(format!(
            "file schema {schema} is newer than {SCHEMA}, the last this reader knows"
        )));
    }
    let mut unknown_in = Vec::new();
    let mut binding = false;
    let value = serde_ignored::deserialize(toml::Deserializer::parse(text)?, |path| {
        // `?` marks an optional value on the way, which is not part of a name.
        let path = path.to_string().replace("?.", "");
        if path == "schema" {
            return;
        }
        let (table, name) = path.rsplit_once('.').unwrap_or(("", &path));
        let name = name.to_ascii_lowercase();
        binding |= BINDING.iter().any(|word| name.contains(word));
        unknown_in.push(if table.is_empty() {
            "the top level".to_owned()
        } else {
            table.to_owned()
        });
    })?;
    Ok(Parsed {
        value,
        unknown_in,
        binding,
    })
}

impl<T> Parsed<T> {
    /// The value, saying on stderr what was passed over; or why the file is refused.
    /// `strict` is for the files' owner: no unknown field at all.
    pub fn accept(mut self, file: &Path, strict: bool) -> Result<T, String> {
        if self.unknown_in.is_empty() {
            return Ok(self.value);
        }
        let count = self.unknown_in.len();
        self.unknown_in.sort();
        self.unknown_in.dedup();
        let what = format!(
            "{}: {count} unknown field(s) in {}",
            file.display(),
            self.unknown_in.join(", ")
        );
        if self.binding {
            Err(format!("{what}, one about zones, prices or rights"))
        } else if strict {
            Err(what)
        } else {
            // Nothing is left to tell if stderr is gone.
            let _ = writeln!(std::io::stderr(), "notice: {what}: passed over");
            Ok(self.value)
        }
    }
}
