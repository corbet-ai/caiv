//! How a data file that other repositories read is read: a field this reader does not know
//! is passed over with a notice, so that an added field holds nobody up. Not so for one
//! about zones, prices or rights, at any depth, which is refused, and the repository that
//! owns the files refuses every unknown field. A `schema` number raised over [`SCHEMA`] says that a field
//! changed its meaning; such a file is refused.

use std::io::Write as _;
use std::path::Path;

use serde::de::{DeserializeOwned, Error as _};

/// The highest file schema this reader knows; a file that names none is of schema 1.
pub const SCHEMA: u32 = 1;

/// A field whose name holds one of these is about zones, prices or rights.
const BINDING_PART: [&str; 10] = [
    "zone", "price", "cost", "allow", "deny", "enable", "only", "right", "forbid", "exclude",
];

/// So is a field of exactly one of these names; as parts they would catch `offset`.
const BINDING_WHOLE: [&str; 2] = ["off", "serves"];

/// A parsed data file and where it holds fields this reader does not know.
#[derive(Debug)]
pub struct Parsed<T> {
    value: T,
    /// Per unknown field the table it stands in: known names and indexes only. The field's
    /// own name is the file's text and is not kept.
    unknown_in: Vec<String>,
    binding: bool,
}

/// Parse a data file. Any schema but [`SCHEMA`] is an error; unknown fields are noted for
/// [`Parsed::accept`].
pub fn parse<T: DeserializeOwned>(text: &str) -> Result<Parsed<T>, toml::de::Error> {
    #[derive(serde::Deserialize)]
    struct Head {
        schema: Option<u32>,
    }
    if let Some(schema) = toml::from_str::<Head>(text)?.schema
        && schema != SCHEMA
    {
        if schema > SCHEMA {
            return Err(toml::de::Error::custom(format!(
                "file schema {schema} is newer than {SCHEMA}, the last this reader knows"
            )));
        }
        return Err(toml::de::Error::custom(format!(
            "unsupported file schema {schema} (expected {SCHEMA})"
        )));
    }
    let mut unknown = Vec::new();
    let value = serde_ignored::deserialize(toml::Deserializer::parse(text)?, |path| {
        unknown.push(steps(&path));
    })?;
    // The reader skips what an unknown field holds; the names in there count too.
    let file = toml::Value::Table(toml::from_str(text)?);
    let mut unknown_in = Vec::new();
    let mut binding = false;
    for path in unknown {
        let Some((Step::Key(name), table)) = path.split_last() else {
            continue;
        };
        if table.is_empty() && name == "schema" {
            continue;
        }
        binding |= binds(name) || at(&file, &path).is_none_or(holds_binding);
        let table: Vec<String> = table.iter().map(Step::to_string).collect();
        unknown_in.push(if table.is_empty() {
            "the top level".to_owned()
        } else {
            table.join(".")
        });
    }
    Ok(Parsed {
        value,
        unknown_in,
        binding,
    })
}

/// One step on the way to a field. Kept apart, not as text: a quoted name may hold a dot.
enum Step {
    Key(String),
    Index(usize),
}

impl std::fmt::Display for Step {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Step::Key(key) => f.write_str(key),
            Step::Index(index) => write!(f, "{index}"),
        }
    }
}

fn steps(path: &serde_ignored::Path<'_>) -> Vec<Step> {
    use serde_ignored::Path as At;
    let (parent, step) = match path {
        At::Root => return Vec::new(),
        At::Seq { parent, index } => (parent, Some(Step::Index(*index))),
        At::Map { parent, key } => (parent, Some(Step::Key(key.clone()))),
        At::Some { parent } | At::NewtypeStruct { parent } | At::NewtypeVariant { parent } => {
            (parent, None)
        }
    };
    let mut steps = steps(parent);
    steps.extend(step);
    steps
}

fn at<'v>(file: &'v toml::Value, path: &[Step]) -> Option<&'v toml::Value> {
    path.iter().try_fold(file, |value, step| match step {
        Step::Key(key) => value.get(key.as_str()),
        Step::Index(index) => value.get(*index),
    })
}

fn binds(name: &str) -> bool {
    let name = name.to_ascii_lowercase();
    BINDING_WHOLE.contains(&name.as_str()) || BINDING_PART.iter().any(|word| name.contains(word))
}

/// Whether a name anywhere below `value` is about zones, prices or rights.
fn holds_binding(value: &toml::Value) -> bool {
    match value {
        toml::Value::Table(table) => table
            .iter()
            .any(|(name, value)| binds(name) || holds_binding(value)),
        toml::Value::Array(items) => items.iter().any(holds_binding),
        _ => false,
    }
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
